//! The gate, against a real router.
//!
//! The unit tests next door check the pieces; these check the thing
//! everybody actually relies on — that a request without a session
//! does not reach `/devices`, and that one with a session that has
//! since been revoked does not either.

use crate::api_token::{KEY, STORE_LOCK};
use crate::auth::session::{self, Session};
use crate::publish::DevicePublisher;
use crate::secrets::{MemorySecrets, SecretStore};
use crate::server::router;
use crate::state::AppState;
use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use niles_config::ConfigStore;
use niles_core::{DeviceRegistry, EventBus};
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

const SECRET_VAR: &str = "NILES_TEST_AUTH_SESSION_SECRET";
const SECRET: &str = "a-key-that-outlives-a-restart";
const CLIENT_ID_VAR: &str = "NILES_TEST_AUTH_CLIENT_ID";
const CLIENT_SECRET_VAR: &str = "NILES_TEST_AUTH_CLIENT_SECRET";

#[derive(Clone)]
struct NoopPublisher;

#[async_trait]
impl DevicePublisher for NoopPublisher {
    async fn publish(&self, _topic: String, _payload: Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}

fn set_env() {
    // SAFETY: these are test-only variable names nothing else reads.
    unsafe {
        std::env::set_var(SECRET_VAR, SECRET);
        std::env::set_var(CLIENT_ID_VAR, "client-id");
        std::env::set_var(CLIENT_SECRET_VAR, "client-secret");
    }
}

/// The base fixture plus an `[auth]` section listing `allowed`, with
/// `api_token` as the key when given — set in an environment variable
/// of its own, so tests running side by side cannot see each other's.
fn app_allowing(allowed: &str, api_token: Option<&str>) -> axum::Router {
    let var = api_token.map(|token| {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let var = format!(
            "NILES_TEST_GATE_API_TOKEN_{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        // SAFETY: a test-only variable name nothing else reads.
        unsafe { std::env::set_var(&var, token) };
        var
    });
    router(state_allowing(allowed, var.as_deref(), None))
}

fn state_allowing(
    allowed: &str,
    api_token_env: Option<&str>,
    secrets: Option<Arc<dyn SecretStore>>,
) -> AppState {
    set_env();
    let token_line = api_token_env
        .map(|var| {
            format!(
                "api_token_env = \"{var}\"
"
            )
        })
        .unwrap_or_default();
    let toml = format!(
        "{}
[auth]
github_client_id_env = \"{CLIENT_ID_VAR}\"
         github_client_secret_env = \"{CLIENT_SECRET_VAR}\"
         session_secret_env = \"{SECRET_VAR}\"
{token_line}{allowed}
",
        crate::config_tests::base_toml()
    );
    let store = Arc::new(ConfigStore::from_str_in_memory(&toml).expect("fixture is valid"));
    AppState::new(
        Arc::new(DeviceRegistry::new()),
        Arc::new(NoopPublisher) as Arc<dyn DevicePublisher>,
        Arc::new(niles_mqtt::CommandRouter::z2m_only("zigbee2mqtt")),
        EventBus::default(),
    )
    .with_config_store(Some(store))
    .with_secrets(secrets)
}

/// `[auth]` naming variables that are not set — a platform that dropped
/// the keys on the way in.
fn app_with_unreadable_secrets() -> axum::Router {
    let toml = format!(
        "{}
[auth]
github_client_id_env = \"NILES_TEST_AUTH_NEVER_SET_ID\"
         github_client_secret_env = \"NILES_TEST_AUTH_NEVER_SET_SECRET\"
         session_secret_env = \"NILES_TEST_AUTH_NEVER_SET_SESSION\"
allowed = []
",
        crate::config_tests::base_toml()
    );
    let store = Arc::new(ConfigStore::from_str_in_memory(&toml).expect("fixture is valid"));
    let state = AppState::new(
        Arc::new(DeviceRegistry::new()),
        Arc::new(NoopPublisher) as Arc<dyn DevicePublisher>,
        Arc::new(niles_mqtt::CommandRouter::z2m_only("zigbee2mqtt")),
        EventBus::default(),
    )
    .with_config_store(Some(store));
    router(state)
}

fn signed_in_as(email: &str) -> String {
    let token = session::sign(SECRET, &Session::new(email, None));
    format!("{}={token}", session::COOKIE)
}

async fn send(app: &axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

fn get_with(uri: &str, name: header::HeaderName, value: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .header(name, value)
        .body(Body::empty())
        .unwrap()
}

const ONE_PERSON: &str = r#"allowed = [{ email = "mark@example.com" }]"#;

// Both found in an outside review: `Accept` is the caller's to set, and
// saying it took HTML used to walk straight past the gate into any route.
#[tokio::test]
async fn asking_for_html_does_not_open_the_api() {
    let app = app_allowing(ONE_PERSON, None);
    let request = get_with("/config", header::ACCEPT, "text/html");
    let response = app.oneshot(request).await.unwrap();
    // The sign-in page, or nothing at all — never the config.
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert!(
        !String::from_utf8_lossy(&body).contains("\"effective\""),
        "the config leaked"
    );
}

#[tokio::test]
async fn asking_for_html_does_not_let_a_change_through() {
    let app = app_allowing(ONE_PERSON, None);
    let request = Request::builder()
        .method("PATCH")
        .uri("/config")
        .header(header::ACCEPT, "text/html")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"lighting":{"daytime_brightness":42}}"#))
        .unwrap();
    let (status, body) = send(&app, request).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "write result: {body}");
}

#[tokio::test]
async fn nobody_listed_means_everything_is_open() {
    // A fresh install has to be usable, or there is no way to add the
    // first person. This is the bootstrap, and it is deliberate.
    let app = app_allowing("allowed = []", None);
    assert_eq!(send(&app, get("/devices")).await.0, StatusCode::OK);
}

#[tokio::test]
async fn with_somebody_listed_a_stranger_is_refused() {
    let app = app_allowing(ONE_PERSON, None);
    assert_eq!(
        send(&app, get("/devices")).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn a_session_for_an_allowed_address_gets_in() {
    let app = app_allowing(ONE_PERSON, None);
    let request = get_with(
        "/devices",
        header::COOKIE,
        &signed_in_as("mark@example.com"),
    );
    assert_eq!(send(&app, request).await.0, StatusCode::OK);
}

#[tokio::test]
async fn taking_somebody_off_the_list_revokes_the_cookie_they_already_hold() {
    // The reason the cookie carries the address rather than a session
    // id: the list is read now, not when the cookie was signed.
    let app = app_allowing(ONE_PERSON, None);
    let request = get_with(
        "/devices",
        header::COOKIE,
        &signed_in_as("majse@example.com"),
    );
    assert_eq!(
        send(&app, request).await.0,
        StatusCode::UNAUTHORIZED,
        "a validly-signed cookie for somebody not on the list is nobody"
    );
}

#[tokio::test]
async fn a_cookie_signed_with_another_key_is_refused() {
    let app = app_allowing(ONE_PERSON, None);
    let forged = session::sign("not-our-key", &Session::new("mark@example.com", None));
    let request = get_with(
        "/devices",
        header::COOKIE,
        &format!("{}={forged}", session::COOKIE),
    );
    assert_eq!(send(&app, request).await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_operator_token_gets_in_without_being_a_person() {
    // This is how `/logs` stays readable from a terminal, and the way
    // back in if the list is ever emptied.
    let app = app_allowing(ONE_PERSON, Some("operator-token"));
    let request = get_with("/devices", header::AUTHORIZATION, "Bearer operator-token");
    assert_eq!(send(&app, request).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_wrong_token_is_still_refused() {
    let app = app_allowing(ONE_PERSON, Some("operator-token"));
    let request = get_with("/devices", header::AUTHORIZATION, "Bearer not-the-token");
    assert_eq!(send(&app, request).await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_empty_token_setting_is_not_a_password_of_nothing() {
    // A placeholder nobody filled in must not authenticate anybody.
    let app = app_allowing(ONE_PERSON, Some("   "));
    let request = get_with("/devices", header::AUTHORIZATION, "Bearer ");
    assert_eq!(send(&app, request).await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_liveness_probe_never_needs_a_session() {
    let app = app_allowing(ONE_PERSON, None);
    assert_eq!(send(&app, get("/healthz")).await.0, StatusCode::OK);
}

#[tokio::test]
async fn the_page_is_still_served_so_it_can_show_a_sign_in_screen() {
    // Redirecting a navigation would mean the UI never gets to ask who
    // it is talking to.
    let app = app_allowing(ONE_PERSON, None);
    let request = get_with("/", header::ACCEPT, "text/html");
    let status = app.oneshot(request).await.unwrap().status();
    assert_ne!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn status_says_whether_to_offer_a_sign_in_button() {
    let app = app_allowing(ONE_PERSON, None);
    let (status, body) = send(&app, get("/auth/status")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["enabled"], true);
    assert_eq!(body["signed_in_as"], Value::Null);
}

#[tokio::test]
async fn status_names_who_is_signed_in() {
    let app = app_allowing(ONE_PERSON, None);
    let request = get_with(
        "/auth/status",
        header::COOKIE,
        &signed_in_as("mark@example.com"),
    );
    let (_, body) = send(&app, request).await;
    assert_eq!(body["signed_in_as"], "mark@example.com");
}

#[tokio::test]
async fn status_does_not_name_somebody_who_has_been_removed() {
    let app = app_allowing(ONE_PERSON, None);
    let request = get_with(
        "/auth/status",
        header::COOKIE,
        &signed_in_as("majse@example.com"),
    );
    let (_, body) = send(&app, request).await;
    assert_eq!(body["signed_in_as"], Value::Null);
}

#[tokio::test]
async fn the_config_routes_are_behind_the_gate_too() {
    // The allowlist itself lives there, so leaving it open would mean
    // anybody could add themselves.
    let app = app_allowing(ONE_PERSON, None);
    for path in [
        "/config",
        "/config/history",
        "/logs",
        "/system/restart",
        "/system/update",
    ] {
        assert_eq!(
            send(&app, get(path)).await.0,
            StatusCode::UNAUTHORIZED,
            "{path} must be behind the gate"
        );
    }
}

// Only meaningful with the bundle embedded: without the `ui`
// feature there are no assets, and nothing extra is public.
#[cfg(feature = "ui")]
#[tokio::test]
async fn the_pages_own_assets_are_served_to_somebody_not_signed_in_yet() {
    // The shell is useless without its script, and a browser asks for
    // that with `Accept: */*` — so gating on "does it want HTML" alone
    // serves the page and then refuses the JavaScript that would have
    // drawn the sign-in screen on it.
    let app = app_allowing(ONE_PERSON, None);
    let (status, _) = send(&app, get("/manifest.webmanifest")).await;
    assert_eq!(status, StatusCode::OK, "the app must be able to boot");
}

// Only meaningful with the bundle embedded: without the `ui`
// feature there are no assets, and nothing extra is public.
#[cfg(feature = "ui")]
#[tokio::test]
async fn a_ui_asset_is_public_but_an_api_route_of_the_same_shape_is_not() {
    // The rule is "is this a file the bundle ships", not "does the path
    // look static" — so a route added later is still behind the gate.
    let app = app_allowing(ONE_PERSON, None);
    assert_eq!(send(&app, get("/icon-192.png")).await.0, StatusCode::OK);
    assert_eq!(send(&app, get("/favicon.ico")).await.0, StatusCode::OK);
    assert_eq!(
        send(&app, get("/assets/there-is-no-such-file.js")).await.0,
        StatusCode::UNAUTHORIZED,
        "a path that merely looks like an asset is not one"
    );
}

#[tokio::test]
async fn every_route_this_api_serves_is_either_named_public_or_refused() {
    // The check somebody should be able to read before exposing this to
    // the internet: the list of what answers without a session, in one
    // place, with everything else proven closed.
    let app = app_allowing(ONE_PERSON, None);

    // Public, each for a stated reason.
    for (path, why) in [
        ("/healthz", "a liveness probe cannot hold a session"),
        (
            "/auth/status",
            "asking whether to sign in cannot require it",
        ),
    ] {
        assert_eq!(
            send(&app, get(path)).await.0,
            StatusCode::OK,
            "{path}: {why}"
        );
    }

    // Everything that carries or changes state.
    for path in [
        "/auth/api-token",
        "/devices",
        "/rooms/kitchen",
        "/config",
        "/config/history",
        "/logs",
        "/events/stream",
        "/system/restart",
        "/system/update",
    ] {
        assert_eq!(
            send(&app, get(path)).await.0,
            StatusCode::UNAUTHORIZED,
            "{path} answered without a session"
        );
    }

    // And the writes, which is where it would actually hurt.
    for (method, path) in [
        ("POST", "/rooms/kitchen"),
        ("POST", "/rooms/kitchen/ceiling"),
        ("POST", "/config/undo"),
        ("POST", "/auth/api-token/rotate"),
        ("POST", "/system/restart"),
        ("POST", "/system/update/check"),
        ("PATCH", "/config"),
        ("DELETE", "/config/lighting.daytime_brightness"),
    ] {
        let request = Request::builder()
            .uri(path)
            .method(method)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))
            .unwrap();
        assert_eq!(
            send(&app, request).await.0,
            StatusCode::UNAUTHORIZED,
            "{method} {path} was accepted without a session"
        );
    }
}

#[tokio::test]
async fn status_tells_a_missing_secret_apart_from_an_empty_list() {
    // Both report sign-in as off. Only one of them is open to anybody,
    // and from outside this is the only way to see which.
    let waiting = app_allowing("allowed = []", None);
    let (_, body) = send(&waiting, get("/auth/status")).await;
    assert_eq!(body["enabled"], false);
    assert_eq!(
        body["configured"], true,
        "secrets are readable; this install is merely waiting for its first person"
    );

    let broken = app_with_unreadable_secrets();
    let (_, body) = send(&broken, get("/auth/status")).await;
    assert_eq!(body["enabled"], false);
    assert_eq!(
        body["configured"], false,
        "the secrets never arrived, and saying so is the whole point"
    );
}

#[tokio::test]
async fn status_says_when_people_are_listed_but_there_is_no_github_app() {
    // Sign-in is off and Niles is open, with a list on the page that
    // reads as though it were on. The page has to be able to say so.
    let toml = format!(
        "{}\n[auth]\n{ONE_PERSON}\n",
        crate::config_tests::base_toml()
    );
    let store = Arc::new(ConfigStore::from_str_in_memory(&toml).expect("fixture is valid"));
    let app = router(
        AppState::new(
            Arc::new(DeviceRegistry::new()),
            Arc::new(NoopPublisher) as Arc<dyn DevicePublisher>,
            Arc::new(niles_mqtt::CommandRouter::z2m_only("zigbee2mqtt")),
            EventBus::default(),
        )
        .with_config_store(Some(store)),
    );
    let (_, body) = send(&app, get("/auth/status")).await;
    assert_eq!(body["enabled"], false);
    assert_eq!(body["github_app"], false);

    let (_, body) = send(&app_allowing(ONE_PERSON, None), get("/auth/status")).await;
    assert_eq!(body["github_app"], true);
}

fn with_key(uri: &str, method: &str, token: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .method(method)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap()
}

fn as_mark(uri: &str, method: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .method(method)
        .header(header::COOKIE, signed_in_as("mark@example.com"))
        .body(Body::empty())
        .unwrap()
}

/// A secret store holding `key` as the API key, and loaded, as startup
/// leaves it.
fn keeping(key: Option<&str>) -> Arc<MemorySecrets> {
    let store = MemorySecrets::default();
    if let Some(key) = key {
        store.0.lock().unwrap().insert(KEY.into(), key.into());
    }
    niles_config::secrets::load(store.0.lock().unwrap().clone());
    Arc::new(store)
}

#[tokio::test]
async fn the_api_key_is_shown_to_a_person_and_not_to_the_key() {
    // A key that leaked must not be able to read its own replacement,
    // or rotate it to lock the household out of its scripts.
    let _guard = STORE_LOCK.lock().await;
    let store = keeping(Some("current-key"));
    let app = router(state_allowing(ONE_PERSON, None, Some(store.clone())));

    assert_eq!(
        send(&app, get("/auth/api-token")).await.0,
        StatusCode::UNAUTHORIZED
    );
    let refused = with_key("/auth/api-token", "GET", "current-key");
    assert_eq!(send(&app, refused).await.0, StatusCode::FORBIDDEN);
    let refused = with_key("/auth/api-token/rotate", "POST", "current-key");
    assert_eq!(send(&app, refused).await.0, StatusCode::FORBIDDEN);
    assert_eq!(
        store.0.lock().unwrap().get(KEY).map(String::as_str),
        Some("current-key"),
        "the key rotated itself"
    );

    let (status, body) = send(&app, as_mark("/auth/api-token", "GET")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["source"], "stored");
    assert_eq!(body["token"], "current-key");
    assert_eq!(body["writable"], true);
}

#[tokio::test]
async fn a_new_key_works_at_once_and_the_old_one_stops() {
    let _guard = STORE_LOCK.lock().await;
    let store = keeping(Some("old-key"));
    let app = router(state_allowing(ONE_PERSON, None, Some(store)));
    let devices = |token: &str| with_key("/devices", "GET", token);
    assert_eq!(send(&app, devices("old-key")).await.0, StatusCode::OK);

    let (status, body) = send(&app, as_mark("/auth/api-token/rotate", "POST")).await;
    assert_eq!(status, StatusCode::OK);
    let new = body["token"].as_str().expect("the new key is shown once");
    assert_ne!(new, "old-key");
    assert_eq!(new.len(), 64);

    assert_eq!(
        send(&app, devices("old-key")).await.0,
        StatusCode::UNAUTHORIZED,
        "the old key still works"
    );
    assert_eq!(send(&app, devices(new)).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_key_from_the_environment_is_neither_shown_nor_replaced() {
    const VAR: &str = "NILES_TEST_GATE_API_TOKEN_FROM_ENV";
    // SAFETY: a test-only variable name nothing else reads.
    unsafe { std::env::set_var(VAR, "from-the-environment") };
    let store: Arc<dyn SecretStore> = Arc::new(MemorySecrets::default());
    let app = router(state_allowing(ONE_PERSON, Some(VAR), Some(store)));

    let (status, body) = send(&app, as_mark("/auth/api-token", "GET")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["source"], "environment");
    assert_eq!(body["env_var"], VAR);
    assert!(body.get("token").is_none(), "{body}");

    let (status, _) = send(&app, as_mark("/auth/api-token/rotate", "POST")).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let devices = with_key("/devices", "GET", "from-the-environment");
    assert_eq!(send(&app, devices).await.0, StatusCode::OK);
}

#[tokio::test]
async fn without_a_database_there_is_no_key_and_none_can_be_made() {
    let _guard = STORE_LOCK.lock().await;
    keeping(None);
    let app = router(state_allowing(ONE_PERSON, None, None));

    let (status, body) = send(&app, as_mark("/auth/api-token", "GET")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["source"], "none");
    assert_eq!(body["writable"], false);

    let (status, _) = send(&app, as_mark("/auth/api-token/rotate", "POST")).await;
    assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
}

#[tokio::test]
async fn a_plugins_webhook_answers_without_a_session_and_its_sign_in_routes_do_not() {
    let fake = Arc::new(crate::plugins::tests::Fake::default());
    let app = router(state_allowing(ONE_PERSON, None, None).with_plugins(Some(fake.clone())));
    let request = |method: &str, uri: &str| {
        Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap()
    };

    // A service calling: it has the token, and no session to show.
    let (status, _) = send(&app, request("POST", "/plugins/withings/hook/ab12")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fake.hooks.lock().unwrap().len(), 1);
    // A service checking the callback address answers.
    let (status, _) = send(&app, request("HEAD", "/plugins/withings/callback")).await;
    assert_eq!(status, StatusCode::OK);

    // A person's browser, and the panel's own buttons, sign in first.
    for (method, uri) in [
        ("GET", "/plugins/withings/callback?code=x&state=y"),
        ("GET", "/plugins/withings/connect"),
        ("POST", "/plugins/withings/rotate-hook"),
    ] {
        let (status, _) = send(&app, request(method, uri)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
    assert!(fake.completed.lock().unwrap().is_empty());
}
