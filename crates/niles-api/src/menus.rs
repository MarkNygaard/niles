//! The signed-in person's own menu: their arrangement of the avatar menu
//! and the main navigation, artifacts included, in place of the
//! household's `[menu]` lists.
//!
//! Only a session's own, like notifications: whose it is comes from the
//! session, never from the request.

use crate::chat::{Failure, failed};
use crate::state::AppState;
use async_trait::async_trait;
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use niles_db::PersonMenu;
use serde::Serialize;

/// Where people's menus are kept.
#[async_trait]
pub trait Menus: Send + Sync {
    async fn get(&self, person: &str) -> Result<Option<PersonMenu>, String>;
    async fn set(&self, person: &str, menu: &PersonMenu) -> Result<(), String>;
    async fn forget(&self, person: &str) -> Result<bool, String>;
}

#[async_trait]
impl Menus for niles_db::PostgresPersonMenus {
    async fn get(&self, person: &str) -> Result<Option<PersonMenu>, String> {
        niles_db::PostgresPersonMenus::get(self, person).await
    }

    async fn set(&self, person: &str, menu: &PersonMenu) -> Result<(), String> {
        niles_db::PostgresPersonMenus::set(self, person, menu).await
    }

    async fn forget(&self, person: &str) -> Result<bool, String> {
        niles_db::PostgresPersonMenus::forget(self, person).await
    }
}

#[derive(Debug, Serialize)]
pub struct Own {
    /// Theirs, or `None` while they follow the household's.
    pub menu: Option<PersonMenu>,
    /// False without a database: there is only the household's menu,
    /// and the app offers no menu of their own.
    pub kept: bool,
}

/// The person key of whoever is signed in. Nobody signed in has no menu
/// of their own; the household's is in the config.
fn signed_in(state: &AppState, headers: &HeaderMap) -> Result<String, Failure> {
    let config = state.config.as_ref().map(|c| c.current());
    let email = config
        .as_ref()
        .and_then(|config| crate::auth::signed_in_as(headers, config));
    let (Some(config), Some(email)) = (config, email) else {
        return Err(failed(
            StatusCode::UNAUTHORIZED,
            "sign in to have a menu of your own".into(),
        ));
    };
    let speaker = config
        .auth
        .person_for(&email)
        .and_then(|p| p.speaker.clone());
    Ok(niles_training::person_key(speaker.as_deref(), &email))
}

fn store(state: &AppState) -> Result<&dyn Menus, Failure> {
    state.menus.as_deref().ok_or_else(|| {
        failed(
            StatusCode::NOT_IMPLEMENTED,
            "a menu of your own needs a database".into(),
        )
    })
}

fn storage(e: String) -> Failure {
    failed(StatusCode::BAD_GATEWAY, e)
}

/// `GET /me/menu`
pub async fn get(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<Own>, Failure> {
    let person = signed_in(&state, &headers)?;
    let Some(menus) = state.menus.as_deref() else {
        return Ok(Json(Own {
            menu: None,
            kept: false,
        }));
    };
    let menu = menus.get(&person).await.map_err(storage)?;
    Ok(Json(Own { menu, kept: true }))
}

/// `PUT /me/menu`: the whole arrangement, replacing theirs.
pub async fn set(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(menu): Json<PersonMenu>,
) -> Result<Json<Own>, Failure> {
    let person = signed_in(&state, &headers)?;
    let menus = store(&state)?;
    niles_config::menu::validate_own(&menu.avatar, &menu.main, &menu.hidden)
        .map_err(|e| failed(StatusCode::BAD_REQUEST, e.to_string()))?;
    menus.set(&person, &menu).await.map_err(storage)?;
    Ok(Json(Own {
        menu: Some(menu),
        kept: true,
    }))
}

/// `DELETE /me/menu`: back to the household's.
pub async fn forget(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, Failure> {
    let person = signed_in(&state, &headers)?;
    store(&state)?.forget(&person).await.map_err(storage)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::session::{self, Session};
    use crate::publish::DevicePublisher;
    use axum::body::Body;
    use axum::http::{Request, header};
    use http_body_util::BodyExt;
    use niles_core::EventBus;
    use serde_json::{Value, json};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    const SECRET_VAR: &str = "NILES_TEST_MENUS_SESSION_SECRET";
    const SECRET: &str = "the-menus-page-secret";

    struct NoopPublisher;

    #[async_trait]
    impl DevicePublisher for NoopPublisher {
        async fn publish(&self, _topic: String, _payload: Vec<u8>) -> Result<(), String> {
            Ok(())
        }
    }

    #[derive(Default)]
    struct MemoryMenus(Mutex<HashMap<String, PersonMenu>>);

    #[async_trait]
    impl Menus for MemoryMenus {
        async fn get(&self, person: &str) -> Result<Option<PersonMenu>, String> {
            Ok(self.0.lock().unwrap().get(person).cloned())
        }

        async fn set(&self, person: &str, menu: &PersonMenu) -> Result<(), String> {
            self.0
                .lock()
                .unwrap()
                .insert(person.to_string(), menu.clone());
            Ok(())
        }

        async fn forget(&self, person: &str) -> Result<bool, String> {
            Ok(self.0.lock().unwrap().remove(person).is_some())
        }
    }

    fn app(kept: bool) -> axum::Router {
        // SAFETY: test-only variables nothing else reads.
        unsafe {
            std::env::set_var(SECRET_VAR, SECRET);
            std::env::set_var("NILES_TEST_MENUS_CLIENT_ID", "id");
            std::env::set_var("NILES_TEST_MENUS_CLIENT_SECRET", "secret");
        }
        let toml = format!(
            r#"{}
[auth]
github_client_id_env = "NILES_TEST_MENUS_CLIENT_ID"
github_client_secret_env = "NILES_TEST_MENUS_CLIENT_SECRET"
session_secret_env = "{SECRET_VAR}"
allowed = [
  {{ email = "mark@example.com", speaker = "mark" }},
  {{ email = "majse@example.com", speaker = "majse" }},
]
"#,
            crate::config_tests::base_toml()
        );
        let config = Arc::new(niles_config::ConfigStore::from_str_in_memory(&toml).unwrap());
        let state = AppState::new(
            Arc::new(niles_core::DeviceRegistry::new()),
            Arc::new(NoopPublisher) as Arc<dyn DevicePublisher>,
            Arc::new(niles_mqtt::CommandRouter::z2m_only("zigbee2mqtt")),
            EventBus::default(),
        )
        .with_config_store(Some(config))
        .with_menus(kept.then(|| Arc::new(MemoryMenus::default()) as Arc<dyn Menus>));
        crate::server::router(state)
    }

    async fn send(
        app: &axum::Router,
        email: Option<&str>,
        method: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder()
            .method(method)
            .uri("/me/menu")
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(email) = email {
            builder = builder.header(
                header::COOKIE,
                format!(
                    "{}={}",
                    session::COOKIE,
                    session::sign(SECRET, &Session::new(email, None))
                ),
            );
        }
        let req = builder
            .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    fn thailand() -> Value {
        json!({ "avatar": ["settings", "artifact:12"], "main": ["chat"], "hidden": [] })
    }

    #[tokio::test]
    async fn nobody_has_their_own_menu_until_they_arrange_one() {
        let app = app(true);
        let (status, body) = send(&app, Some("mark@example.com"), "GET", None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body, json!({ "menu": null, "kept": true }));
    }

    #[tokio::test]
    async fn a_menu_kept_is_the_callers_alone() {
        let app = app(true);
        let (status, body) = send(&app, Some("mark@example.com"), "PUT", Some(thailand())).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (_, mine) = send(&app, Some("mark@example.com"), "GET", None).await;
        assert_eq!(mine["menu"], thailand());
        let (_, hers) = send(&app, Some("majse@example.com"), "GET", None).await;
        assert_eq!(hers["menu"], Value::Null);
    }

    #[tokio::test]
    async fn forgetting_it_goes_back_to_the_households() {
        let app = app(true);
        send(&app, Some("mark@example.com"), "PUT", Some(thailand())).await;
        let (status, _) = send(&app, Some("mark@example.com"), "DELETE", None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, mine) = send(&app, Some("mark@example.com"), "GET", None).await;
        assert_eq!(mine["menu"], Value::Null);
    }

    #[tokio::test]
    async fn a_menu_breaking_the_rules_is_refused() {
        let app = app(true);
        let hidden_settings = json!({ "avatar": ["settings"], "main": [], "hidden": ["settings"] });
        let (status, body) =
            send(&app, Some("mark@example.com"), "PUT", Some(hidden_settings)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        let odd = json!({ "avatar": ["artifact:abc"], "main": [], "hidden": [] });
        let (status, _) = send(&app, Some("mark@example.com"), "PUT", Some(odd)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn nobody_signed_in_has_no_menu_of_their_own() {
        let app = app(true);
        let (status, _) = send(&app, None, "GET", None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn without_a_database_there_is_only_the_households() {
        let app = app(false);
        let (status, body) = send(&app, Some("mark@example.com"), "GET", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({ "menu": null, "kept": false }));
        let (status, _) = send(&app, Some("mark@example.com"), "PUT", Some(thailand())).await;
        assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
    }
}
