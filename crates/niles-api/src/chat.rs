//! Typing to Niles, from the app — and reading back every conversation,
//! typed or spoken.
//!
//! The same Niles as the one in the kitchen: typed words go through the
//! same intents, tools and memory as spoken ones, so "add milk to the
//! list" means the same thing either way. Each signed-in person has
//! their own conversations, and Niles knows them by the voice their
//! address is linked to: what they said to a satellite is in their chat
//! too, and nobody else's.

use crate::state::AppState;
use async_trait::async_trait;
use axum::Json;
use axum::body::Bytes;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Longer than anybody types into a phone, short enough that a pasted
/// document is refused rather than sent to a model.
const MAX_LEN: usize = 2_000;

/// Which conversation a message goes into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    /// The one going on, if there was a turn in the last few minutes;
    /// otherwise a new one.
    Latest,
    New,
    Continue(i64),
}

/// What answers the app's chat. Implemented by the binary, which owns
/// the dispatch this hands typed words to and the record it keeps.
///
/// `who` is the signed-in address and `speaker` the voice it is linked
/// to: the two together decide whose conversations these are, so what
/// somebody said to a satellite is theirs in the app too.
#[async_trait]
pub trait Chat: Send + Sync {
    /// Answer one message, in the conversation `into` names. The
    /// files on it were checked and prepared before they got here;
    /// a message with any always reaches the assistant.
    async fn reply(
        &self,
        who: &str,
        speaker: Option<&str>,
        text: &str,
        attachments: Vec<Upload>,
        into: Where,
    ) -> Result<Reply, String>;

    /// Their conversations, newest first.
    async fn conversations(&self, who: &str, speaker: Option<&str>) -> Vec<Summary>;

    /// One of theirs, every turn of it.
    async fn conversation(&self, who: &str, speaker: Option<&str>, id: i64)
    -> Option<Conversation>;

    /// One attachment of theirs, bytes and all. `None` when it is not
    /// theirs, not in that conversation, or not there at all.
    async fn attachment(
        &self,
        who: &str,
        speaker: Option<&str>,
        conversation: i64,
        id: i64,
    ) -> Option<Served>;

    /// Save, or not, the rule Niles read back in turn `turn` — the tap
    /// on the button under it.
    async fn answer(
        &self,
        who: &str,
        speaker: Option<&str>,
        id: i64,
        turn: usize,
        save: bool,
    ) -> Result<String, Unanswerable>;

    /// Allow, or deny, what an approval card in conversation `id` is
    /// holding — the tap on one of its buttons. Answers what became of
    /// it, in a sentence. `device` is the push address of the device it
    /// was answered on, if any.
    async fn decide(
        &self,
        who: &str,
        speaker: Option<&str>,
        id: i64,
        approval: &str,
        decision: Decision,
        device: Option<&str>,
    ) -> Result<String, Undecidable>;

    /// Forget one of theirs. False when there was none by that id.
    async fn delete(&self, who: &str, speaker: Option<&str>, id: i64) -> bool;

    /// Pin one of theirs to the top of their list, or put it back in date
    /// order. False when there was none by that id.
    async fn pin(&self, who: &str, speaker: Option<&str>, id: i64, pin: Pin) -> bool;

    /// Give one of theirs a new title, already trimmed and at most
    /// [`TITLE_CHARS`] long. An empty one gives back the automatic title,
    /// made again from the first thing said. False when there was none
    /// by that id.
    async fn rename(&self, who: &str, speaker: Option<&str>, id: i64, title: &str) -> bool;

    /// The person added the login a card in conversation `id` asked for,
    /// through `POST /me/logins`. Only its id comes here. The card says
    /// so, and the conversation carries on with the model told the
    /// login's id, label and site. Answers Niles's reply.
    async fn login_added(
        &self,
        who: &str,
        speaker: Option<&str>,
        id: i64,
        request: &str,
        login: i64,
    ) -> Result<String, NotAdded>;

    /// The person typed the code a card in conversation `id` asked for,
    /// on the card. Niles types it into the page, marks the card, and
    /// carries the conversation on; the code reaches nothing else.
    /// Answers Niles's reply.
    async fn code_entered(
        &self,
        who: &str,
        speaker: Option<&str>,
        id: i64,
        request: &str,
        code: niles_logins::Secret,
    ) -> Result<String, NotEntered>;

    /// Words from a recording, by the same speech-to-text the satellites
    /// use. `filename` carries the format: `dictation.webm`, `.mp4`.
    async fn transcribe(&self, audio: Vec<u8>, filename: &str) -> Result<String, String>;
}

/// Why a read-back could not be answered from the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unanswerable {
    NoSuchConversation,
    /// The turn asked nothing to save, or something came after it.
    NothingToAnswer,
}

/// The answer to an approval card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// Allow once.
    Once,
    /// Allow for this conversation: the same tool runs without asking
    /// for the rest of it.
    Conversation,
    Deny,
}

/// Why an approval could not be answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undecidable {
    NoSuchConversation,
    /// No card by that id in the conversation.
    NoSuchApproval,
    /// It was answered already, lapsed, or Niles restarted since: the
    /// call it held is gone.
    NotWaiting,
    /// "Allow for this conversation" on something that is only ever
    /// approved once: a mail.
    OnceOnly,
}

/// Something Niles would not do on the model's word alone, waiting for
/// the person: shown as a card in the chat. What it holds — the tool
/// and its arguments — stays on the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalCard {
    pub id: String,
    /// A question: "Send this email?", "Let Linear create issue?"
    pub title: String,
    /// Whose account, or which add-on.
    pub subtitle: String,
    /// A brand mark's id (`linear`, `google`), or a generic icon's name.
    #[serde(default)]
    pub icon: Option<String>,
    /// What will happen, as labelled values: To, Subject; or a tool's
    /// arguments.
    #[serde(default)]
    pub fields: Vec<CardField>,
    /// A long text shown in full: a mail's body.
    #[serde(default)]
    pub body: Option<String>,
    /// Whether "Allow for this conversation" is offered.
    #[serde(default)]
    pub allow_conversation: bool,
    /// Whether a picture goes with it while it waits: a page's
    /// screenshot, at `/me/approvals/{id}/picture`, gone once it is
    /// answered or lapses.
    #[serde(default)]
    pub picture: bool,
    pub status: ApprovalStatus,
    /// What became of it, once it is not pending: "Sent", the error.
    #[serde(default)]
    pub outcome: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardField {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Allowed,
    Denied,
    Lapsed,
    Failed,
}

/// A site the model found needs a login the person hasn't saved, shown
/// under the reply with Add login. The form behind it posts to
/// `/me/logins` itself, never through the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoginRequest {
    pub id: String,
    /// What the card calls the site: "Shop".
    pub label: String,
    /// The site as its whole origin, an international name in its `xn--` form.
    pub site: String,
    pub status: LoginRequestStatus,
    /// The login it was answered with, once one was added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginRequestStatus {
    Waiting,
    Added,
}

/// Why a card's login could not be answered: the add-login request was
/// refused, and the card stays as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotAdded {
    /// The conversation is not theirs, or there is none by that id.
    NoSuchConversation,
    /// No card by that id in the conversation.
    NoSuchRequest,
    /// The card was answered already: exactly one login is added from
    /// a card.
    NotWaiting,
    /// No login of theirs by that id. The values went to `/me/logins`,
    /// so the id is all that ever reaches this route.
    NoSuchLogin,
    /// The login doesn't name the site the card asked for.
    OtherSite,
    /// Saved logins can't be read right now: the store behind them is
    /// gone, and Niles says so rather than answering with what may be
    /// the wrong login.
    Unavailable,
}

/// A code a site sent the person while Niles signed them in, asked for
/// on a card under the reply. The field behind it posts the code to
/// `/chat/conversations/{id}/code-requests/{request}`, which types it
/// into the page: it is in no turn, log or model message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CodeRequest {
    pub id: String,
    /// The login's label: "Shop".
    pub label: String,
    /// The page's origin, ASCII.
    pub site: String,
    pub status: CodeRequestStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodeRequestStatus {
    Waiting,
    Entered,
    Lapsed,
}

/// Niles handed the browser to the person, on a card under the reply:
/// a CAPTCHA, or something the model can't do. Whether it still waits
/// is the live view's to say (`GET /me/browser`), not the turn's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Handoff {
    pub id: String,
    /// The page's origin, ASCII.
    pub site: String,
    /// Why, in Niles's words or the model's, shown on the card.
    pub why: String,
}

/// Why a card's code could not be taken: the code request was refused,
/// and the card stays as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotEntered {
    /// The conversation is not theirs, or there is none by that id.
    NoSuchConversation,
    /// No card by that id in the conversation.
    NoSuchRequest,
    /// The card was answered already, or it lapsed.
    NotWaiting,
}

/// One exchange: what was said, and what Niles answered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub at: chrono::DateTime<chrono::Utc>,
    pub said: String,
    pub reply: String,
    /// `voice` or `app`.
    pub via: String,
    /// The room a spoken turn was said in.
    #[serde(default)]
    pub room: Option<String>,
    /// What wrote the reply when it was not Niles's own models: the
    /// assistant, `claude` or `chatgpt`.
    #[serde(default)]
    pub by: Option<String>,
    /// The rule Niles read back and asked to save, in this turn.
    #[serde(default)]
    pub proposal: Option<Proposal>,
    /// What this turn left waiting for the person's yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval: Option<ApprovalCard>,
    /// What this turn asked the person to add a login for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_request: Option<LoginRequest>,
    /// What this turn asked the person to type a sign-in code for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_request: Option<CodeRequest>,
    /// The browser Niles handed to the person in this turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff: Option<Handoff>,
    /// The artifacts this turn made or changed, for a card under the
    /// reply. Brought up to date when the conversation is read back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifacts: Vec<niles_artifacts::ArtifactRef>,
    /// The files the person attached to this turn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
}

/// What kind of file is attached. More may follow, so a match on it
/// downstream must not assume these two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AttachmentKind {
    Image,
    Pdf,
}

impl AttachmentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Pdf => "pdf",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "image" => Some(Self::Image),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }
}

/// A file on a turn, as the app sees it. The bytes come from
/// `GET /chat/conversations/{id}/attachments/{a}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: i64,
    pub kind: AttachmentKind,
    /// What the person called it.
    pub name: String,
    /// Its size as kept, in bytes.
    pub size: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
}

/// A file on its way in: checked and, for a picture, already written
/// again by `niles_artifacts::images`.
#[derive(Debug, Clone, PartialEq)]
pub struct Upload {
    pub kind: AttachmentKind,
    pub mime: String,
    pub name: String,
    pub bytes: Vec<u8>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// One attachment on its way out.
#[derive(Debug, Clone, PartialEq)]
pub struct Served {
    pub kind: AttachmentKind,
    pub mime: String,
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    /// "When the office door opens, turn off the office lights."
    pub sentence: String,
    /// The rule a line at a time, made from the rule itself: what Save
    /// saves, shown beside it. Absent from a turn kept before there was
    /// one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_full: Option<String>,
    /// What the rule will not do the way it reads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// The rule itself, so a tap hours later saves what was read back.
    /// Kept, never sent to the app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Summary {
    pub id: i64,
    pub title: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub last_at: chrono::DateTime<chrono::Utc>,
    pub turns: usize,
    /// Whether any of it was said to a satellite.
    pub spoken: bool,
    /// When it was pinned to the top of the list; null when it isn't.
    pub pinned_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// How long a conversation's title may be: the automatic one is the
/// first thing said, cut at a word near this; a name given in the app is
/// refused past it.
pub const TITLE_CHARS: usize = 60;

/// `PUT /chat/conversations/{id}/title`'s body.
#[derive(Deserialize)]
pub struct Rename {
    pub title: String,
}

/// Pin a conversation to the top of the list, or put it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pin {
    Pinned,
    Unpinned,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Conversation {
    pub id: i64,
    pub title: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub last_at: chrono::DateTime<chrono::Utc>,
    pub turns: Vec<Turn>,
}

#[derive(Deserialize)]
pub struct Message {
    pub text: String,
    #[serde(default)]
    pub conversation_id: Option<i64>,
    #[serde(default)]
    pub new: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reply {
    pub reply: String,
    /// The assistant that wrote it, `claude` or `chatgpt`, when one did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    /// Why the assistant did not answer, when one was switched on and
    /// the reply came from Niles's own models instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    /// Which assistant that was, so the app can name it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_from: Option<String>,
    /// The conversation it went into; absent where nothing is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<i64>,
    /// The files that went with the message, as kept: shown on the
    /// bubble without waiting for a refetch.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
}

#[derive(Deserialize)]
pub struct Answer {
    pub turn: usize,
    pub save: bool,
}

#[derive(Serialize)]
pub struct Answered {
    pub reply: String,
}

#[derive(Serialize)]
pub struct Dictated {
    pub text: String,
}

/// A minute of compressed speech is well under a megabyte; this leaves
/// room for a phone that records at a generous bitrate.
pub const MAX_DICTATION_BYTES: usize = 8 * 1024 * 1024;

/// JSON, so the app can show why.
pub(crate) type Failure = (StatusCode, Json<serde_json::Value>);

/// `GET /chat/conversations` — theirs, newest first.
pub async fn conversations(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Summary>>, Failure> {
    let chat = chat(&state)?;
    let (who, speaker) = caller(&state, &headers);
    Ok(Json(chat.conversations(&who, speaker.as_deref()).await))
}

/// `GET /chat/conversations/{id}` — one of theirs.
pub async fn conversation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Conversation>, Failure> {
    let chat = chat(&state)?;
    let (who, speaker) = caller(&state, &headers);
    let mut conversation = chat
        .conversation(&who, speaker.as_deref(), id)
        .await
        .ok_or_else(|| failed(StatusCode::NOT_FOUND, "no such conversation".into()))?;
    // The rule a button would save stays on the server.
    for turn in &mut conversation.turns {
        if let Some(p) = &mut turn.proposal {
            p.rule = None;
        }
    }
    Ok(Json(conversation))
}

/// `POST /chat/conversations/{id}/proposal` — Save, or Don't save.
pub async fn answer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(answer): Json<Answer>,
) -> Result<Json<Answered>, Failure> {
    let chat = chat(&state)?;
    let (who, speaker) = caller(&state, &headers);
    match chat
        .answer(&who, speaker.as_deref(), id, answer.turn, answer.save)
        .await
    {
        Ok(reply) => Ok(Json(Answered { reply })),
        Err(Unanswerable::NoSuchConversation) => {
            Err(failed(StatusCode::NOT_FOUND, "no such conversation".into()))
        }
        Err(Unanswerable::NothingToAnswer) => Err(failed(
            StatusCode::CONFLICT,
            "that has already been answered, or asked nothing to save".into(),
        )),
    }
}

#[derive(Deserialize)]
pub struct Decide {
    pub decision: Decision,
    /// This device's push address, when it has one. It was answered
    /// here, so the push telling the person's devices what became of
    /// it skips this one.
    pub device: Option<String>,
}

/// `POST /chat/conversations/{id}/approvals/{approval}` — Allow once,
/// Allow for this conversation, or Deny.
pub async fn decide(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, approval)): Path<(i64, String)>,
    Json(body): Json<Decide>,
) -> Result<Json<Answered>, Failure> {
    let chat = chat(&state)?;
    let (who, speaker) = caller(&state, &headers);
    chat.decide(
        &who,
        speaker.as_deref(),
        id,
        &approval,
        body.decision,
        body.device.as_deref(),
    )
    .await
    .map(|reply| Json(Answered { reply }))
    .map_err(undecided)
}

/// Why an approval could not be answered, as the app is told it: the
/// same from a card in the chat and from Niles's panel.
pub(crate) fn undecided(why: Undecidable) -> Failure {
    match why {
        Undecidable::NoSuchConversation => {
            failed(StatusCode::NOT_FOUND, "no such conversation".into())
        }
        Undecidable::NoSuchApproval => failed(StatusCode::NOT_FOUND, "no such approval".into()),
        Undecidable::NotWaiting => failed(
            StatusCode::CONFLICT,
            "that is no longer waiting: it was answered, or it lapsed".into(),
        ),
        Undecidable::OnceOnly => failed(
            StatusCode::UNPROCESSABLE_ENTITY,
            "this can only be allowed once".into(),
        ),
    }
}

#[derive(Deserialize)]
pub struct Added {
    pub login: i64,
}

/// `POST /chat/conversations/{id}/login-requests/{request}` — the
/// card's login was added. Only the login's id arrives here, never its
/// values: those went to `/me/logins`, straight from the form.
pub async fn login_added(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, request)): Path<(i64, String)>,
    Json(body): Json<Added>,
) -> Result<Json<Answered>, Failure> {
    let chat = chat(&state)?;
    let (who, speaker) = caller(&state, &headers);
    chat.login_added(&who, speaker.as_deref(), id, &request, body.login)
        .await
        .map(|reply| Json(Answered { reply }))
        .map_err(not_added)
}

/// Why a card's login could not be answered, as the app is told it.
pub(crate) fn not_added(why: NotAdded) -> Failure {
    match why {
        NotAdded::NoSuchConversation => {
            failed(StatusCode::NOT_FOUND, "no such conversation".into())
        }
        NotAdded::NoSuchRequest => failed(StatusCode::NOT_FOUND, "no such login request".into()),
        NotAdded::NotWaiting => failed(
            StatusCode::CONFLICT,
            "a login was already added from that card".into(),
        ),
        NotAdded::NoSuchLogin => failed(StatusCode::NOT_FOUND, "no such login".into()),
        NotAdded::OtherSite => failed(
            StatusCode::UNPROCESSABLE_ENTITY,
            "that login doesn't name the site the card asked for".into(),
        ),
        NotAdded::Unavailable => failed(
            StatusCode::SERVICE_UNAVAILABLE,
            "saved logins can't be read right now".into(),
        ),
    }
}

#[derive(Deserialize)]
pub struct CodeBody {
    pub code: niles_logins::Secret,
}

/// `POST /chat/conversations/{id}/code-requests/{request}` — the code a
/// site sent, typed on its card. It goes to the page and nowhere else.
pub async fn code_entered(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, request)): Path<(i64, String)>,
    body: Result<Json<CodeBody>, JsonRejection>,
) -> Result<Json<Answered>, Failure> {
    let chat = chat(&state)?;
    // The rejection's text can quote the body, which carries the code:
    // it is never echoed.
    let Json(body) = body.map_err(|_| {
        failed(
            StatusCode::BAD_REQUEST,
            "the body must be {\"code\": \"…\"}".into(),
        )
    })?;
    let code = niles_logins::code(body.code).map_err(|_| {
        failed(
            StatusCode::UNPROCESSABLE_ENTITY,
            "a code is 1 to 32 letters, digits and dashes".into(),
        )
    })?;
    let (who, speaker) = caller(&state, &headers);
    chat.code_entered(&who, speaker.as_deref(), id, &request, code)
        .await
        .map(|reply| Json(Answered { reply }))
        .map_err(not_entered)
}

/// Why a card's code could not be taken, as the app is told it.
pub(crate) fn not_entered(why: NotEntered) -> Failure {
    match why {
        NotEntered::NoSuchConversation => {
            failed(StatusCode::NOT_FOUND, "no such conversation".into())
        }
        NotEntered::NoSuchRequest => failed(StatusCode::NOT_FOUND, "no such code request".into()),
        NotEntered::NotWaiting => failed(
            StatusCode::CONFLICT,
            "that card is no longer waiting: a code was entered, or it lapsed".into(),
        ),
    }
}

/// `DELETE /chat/conversations/{id}`
pub async fn delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, Failure> {
    let chat = chat(&state)?;
    let (who, speaker) = caller(&state, &headers);
    if chat.delete(&who, speaker.as_deref(), id).await {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(failed(StatusCode::NOT_FOUND, "no such conversation".into()))
    }
}

/// `PUT /chat/conversations/{id}/pin` — keep it at the top of the list.
pub async fn pin(
    state: State<AppState>,
    headers: HeaderMap,
    id: Path<i64>,
) -> Result<StatusCode, Failure> {
    set_pin(state, headers, id, Pin::Pinned).await
}

/// `DELETE /chat/conversations/{id}/pin` — back in date order.
pub async fn unpin(
    state: State<AppState>,
    headers: HeaderMap,
    id: Path<i64>,
) -> Result<StatusCode, Failure> {
    set_pin(state, headers, id, Pin::Unpinned).await
}

async fn set_pin(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    pin: Pin,
) -> Result<StatusCode, Failure> {
    let chat = chat(&state)?;
    let (who, speaker) = caller(&state, &headers);
    if chat.pin(&who, speaker.as_deref(), id, pin).await {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(failed(StatusCode::NOT_FOUND, "no such conversation".into()))
    }
}

/// `PUT /chat/conversations/{id}/title` — name it. An empty title gives
/// back the automatic one.
pub async fn rename(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    body: Result<Json<Rename>, JsonRejection>,
) -> Result<StatusCode, Failure> {
    let chat = chat(&state)?;
    let Json(body) = body.map_err(|_| {
        failed(
            StatusCode::BAD_REQUEST,
            "the body must be {\"title\": \"…\"}".into(),
        )
    })?;
    let title = body.title.trim();
    if title.chars().count() > TITLE_CHARS {
        return Err(failed(
            StatusCode::BAD_REQUEST,
            format!("a title is at most {TITLE_CHARS} characters"),
        ));
    }
    let (who, speaker) = caller(&state, &headers);
    if chat.rename(&who, speaker.as_deref(), id, title).await {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(failed(StatusCode::NOT_FOUND, "no such conversation".into()))
    }
}

/// `POST /chat` — say something, and get Niles's answer.
///
/// Two body shapes: the usual JSON, and `multipart/form-data` carrying
/// `text`, `conversation_id`, `new` and repeated `files` parts when the
/// message has files on it.
pub async fn send(
    State(state): State<AppState>,
    request: axum::extract::Request,
) -> Result<Json<Reply>, Failure> {
    let chat = chat(&state)?;
    let headers = request.headers().clone();
    let multipart = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.trim_start().starts_with("multipart/form-data"));
    let (message, uploads) = if multipart {
        crate::chat_attachments::read(request, &state).await?
    } else {
        let Json(message) = Json::<Message>::from_request(request, &state)
            .await
            .map_err(|e| failed(StatusCode::BAD_REQUEST, e.body_text()))?;
        (message, Vec::new())
    };
    // `headers` was cloned before the body was consumed: `caller`
    // below still needs it.
    let text = message.text.trim();
    if text.is_empty() && uploads.is_empty() {
        return Err(failed(
            StatusCode::UNPROCESSABLE_ENTITY,
            "say something first".into(),
        ));
    }
    if text.chars().count() > MAX_LEN {
        return Err(failed(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("that is longer than {MAX_LEN} characters"),
        ));
    }
    let (who, speaker) = caller(&state, &headers);
    let into = match (message.conversation_id, message.new) {
        (Some(id), _) => Where::Continue(id),
        (None, true) => Where::New,
        (None, false) => Where::Latest,
    };
    // Raced against its Stop: the losing reply is dropped mid-way, the
    // assistant's process with it, and nothing of the turn is kept.
    let mut turn = state.chat_turns.begin(&who);
    tokio::select! {
        reply = chat.reply(&who, speaker.as_deref(), text, uploads, into) => {
            reply.map(Json).map_err(|e| failed(StatusCode::SERVICE_UNAVAILABLE, e))
        }
        () = turn.stopped() => Err(crate::chat_turns::stopped_failure()),
    }
}

/// `POST /chat/dictation` — a recording in, its words out.
///
/// Only the words come back, not an answer: they go in the message field
/// to be read over before sending, because a misheard word is easier to
/// fix there than after Niles has acted on it.
pub async fn dictation(
    State(state): State<AppState>,
    headers: HeaderMap,
    audio: Bytes,
) -> Result<Json<Dictated>, Failure> {
    let chat = chat(&state)?;
    if audio.is_empty() {
        return Err(failed(
            StatusCode::UNPROCESSABLE_ENTITY,
            "the recording was empty".into(),
        ));
    }
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    chat.transcribe(audio.to_vec(), filename_for(content_type))
        .await
        .map(|text| Json(Dictated { text }))
        .map_err(|e| failed(StatusCode::BAD_GATEWAY, e))
}

/// The name a recording is sent to speech-to-text under, which is how
/// the provider learns its format. Chrome records WebM, Safari MP4.
fn filename_for(content_type: &str) -> &'static str {
    let essence = content_type.split(';').next().unwrap_or_default().trim();
    match essence {
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" | "audio/aac" => "dictation.mp4",
        "audio/ogg" => "dictation.ogg",
        "audio/wav" | "audio/x-wav" | "audio/wave" => "dictation.wav",
        "audio/mpeg" => "dictation.mp3",
        _ => "dictation.webm",
    }
}

pub(crate) fn chat(state: &AppState) -> Result<&Arc<dyn Chat>, Failure> {
    state.chat.as_ref().ok_or_else(|| {
        failed(
            StatusCode::NOT_IMPLEMENTED,
            "this Niles instance has no chat".into(),
        )
    })
}

/// The key the caller's conversations, and everything else of theirs,
/// are kept under.
pub(crate) fn person_of(state: &AppState, headers: &HeaderMap) -> String {
    let (who, speaker) = caller(state, headers);
    niles_training::person_key(speaker.as_deref(), &who)
}

/// Whose conversation this is, and the voice they are linked to.
///
/// The gate has already let the request in, so somebody without a
/// session is the operator's token or a Niles with sign-in off. They
/// share one conversation between them, and nobody's profile.
pub(crate) fn caller(state: &AppState, headers: &HeaderMap) -> (String, Option<String>) {
    let Some(config) = state.config.as_ref().map(|c| c.current()) else {
        return (ANYONE.into(), None);
    };
    match crate::auth::signed_in_as(headers, &config) {
        Some(email) => {
            let speaker = config
                .auth
                .person_for(&email)
                .and_then(|p| p.speaker.clone());
            (email, speaker)
        }
        None => (ANYONE.into(), None),
    }
}

/// The signed-in-less conversation's person, and what a satellite
/// nobody is linked to is kept under. The binary uses it to recognise a
/// chat nobody is signed in to.
pub const ANYONE: &str = "anyone";

pub(crate) fn failed(status: StatusCode, message: String) -> Failure {
    (status, Json(serde_json::json!({ "error": message })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::publish::DevicePublisher;
    use crate::server::router;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use niles_core::{DeviceRegistry, EventBus};
    use serde_json::{Value, json};
    use std::sync::Mutex;
    use tower::ServiceExt;

    struct NoopPublisher;

    #[async_trait]
    impl DevicePublisher for NoopPublisher {
        async fn publish(&self, _topic: String, _payload: Vec<u8>) -> Result<(), String> {
            Ok(())
        }
    }

    /// Echoes, and keeps each caller's conversations as a real one would.
    /// Records the uploads and the target of the last `reply`, for the
    /// multipart tests.
    #[derive(Default)]
    struct Echo {
        conversations: Mutex<Vec<(String, Conversation)>>,
        uploads: Mutex<Vec<Upload>>,
        last_where: Mutex<Option<Where>>,
        /// `(conversation, request, login)` each login-added call arrived
        /// with: the id alone is all a card's login ever is here.
        added: Mutex<Vec<(i64, String, i64)>>,
        /// `(conversation, request, code)` each code-entered call arrived
        /// with: the code goes to the page and this test, never the body.
        codes: Mutex<Vec<(i64, String, String)>>,
        /// `(conversation, id)` the stub says it owns, and the file
        /// there: both must match the ask, the way the real check
        /// matches person, conversation and id.
        served: Mutex<Option<Served>>,
        served_for: Mutex<Option<(i64, i64)>>,
        /// The conversations pinned, when.
        pinned: Mutex<Vec<(i64, chrono::DateTime<chrono::Utc>)>>,
    }

    fn turn(said: &str) -> Turn {
        Turn {
            at: chrono::Utc::now(),
            said: said.into(),
            reply: format!("you said {said}"),
            via: "app".into(),
            room: None,
            by: None,
            proposal: None,
            approval: None,
            login_request: None,
            code_request: None,
            handoff: None,
            artifacts: Vec::new(),
            attachments: Vec::new(),
        }
    }

    #[async_trait]
    impl Chat for Echo {
        async fn reply(
            &self,
            who: &str,
            _speaker: Option<&str>,
            text: &str,
            attachments: Vec<Upload>,
            into: Where,
        ) -> Result<Reply, String> {
            // A turn that would never end but for its Stop.
            if text == "think forever" {
                std::future::pending::<()>().await;
            }
            *self.uploads.lock().unwrap() = attachments;
            *self.last_where.lock().unwrap() = Some(into);
            let mut all = self.conversations.lock().unwrap();
            let target = match into {
                Where::Continue(id) => Some(id),
                Where::New => None,
                Where::Latest => all.iter().rev().find(|(w, _)| w == who).map(|(_, c)| c.id),
            };
            let id = match target.and_then(|id| {
                all.iter_mut()
                    .find(|(w, c)| w == who && c.id == id)
                    .map(|(_, c)| c)
            }) {
                Some(c) => {
                    c.turns.push(turn(text));
                    c.id
                }
                None => {
                    let id = all.len() as i64 + 1;
                    all.push((
                        who.to_string(),
                        Conversation {
                            id,
                            title: text.into(),
                            started_at: chrono::Utc::now(),
                            last_at: chrono::Utc::now(),
                            turns: vec![turn(text)],
                        },
                    ));
                    id
                }
            };
            Ok(Reply {
                reply: format!("you said {text}"),
                via: None,
                fallback: None,
                fallback_from: None,
                conversation_id: Some(id),
                attachments: Vec::new(),
            })
        }

        async fn attachment(
            &self,
            _who: &str,
            _speaker: Option<&str>,
            conversation: i64,
            id: i64,
        ) -> Option<Served> {
            if self.served_for.lock().unwrap().as_ref() == Some(&(conversation, id)) {
                return self.served.lock().unwrap().clone();
            }
            None
        }

        async fn conversations(&self, who: &str, _speaker: Option<&str>) -> Vec<Summary> {
            let pinned = self.pinned.lock().unwrap().clone();
            self.conversations
                .lock()
                .unwrap()
                .iter()
                .rev()
                .filter(|(w, _)| w == who)
                .map(|(_, c)| Summary {
                    id: c.id,
                    title: c.title.clone(),
                    started_at: c.started_at,
                    last_at: c.last_at,
                    turns: c.turns.len(),
                    spoken: false,
                    pinned_at: pinned.iter().find(|(id, _)| *id == c.id).map(|(_, at)| *at),
                })
                .collect()
        }

        async fn pin(&self, who: &str, _speaker: Option<&str>, id: i64, pin: Pin) -> bool {
            let theirs = self
                .conversations
                .lock()
                .unwrap()
                .iter()
                .any(|(w, c)| w == who && c.id == id);
            if theirs {
                let mut pinned = self.pinned.lock().unwrap();
                pinned.retain(|(p, _)| *p != id);
                if pin == Pin::Pinned {
                    pinned.push((id, chrono::Utc::now()));
                }
            }
            theirs
        }

        async fn rename(&self, who: &str, _speaker: Option<&str>, id: i64, title: &str) -> bool {
            let mut all = self.conversations.lock().unwrap();
            let Some((_, c)) = all.iter_mut().find(|(w, c)| w == who && c.id == id) else {
                return false;
            };
            c.title = if title.is_empty() {
                c.turns[0].said.clone()
            } else {
                title.to_string()
            };
            true
        }

        async fn conversation(
            &self,
            who: &str,
            _speaker: Option<&str>,
            id: i64,
        ) -> Option<Conversation> {
            self.conversations
                .lock()
                .unwrap()
                .iter()
                .find(|(w, c)| w == who && c.id == id)
                .map(|(_, c)| {
                    let mut c = c.clone();
                    if let Some(first) = c.turns.first_mut() {
                        first.proposal = Some(Proposal {
                            sentence: "When it is dark, turn on the porch.".into(),
                            in_full: Some(
                                "When:\n  1. The sun sets\nDo:\n  Turn on the porch lights".into(),
                            ),
                            warnings: Vec::new(),
                            rule: Some(json!({ "secret": "rule" })),
                        });
                    }
                    c
                })
        }

        async fn answer(
            &self,
            _who: &str,
            _speaker: Option<&str>,
            _id: i64,
            turn: usize,
            save: bool,
        ) -> Result<String, Unanswerable> {
            match (turn, save) {
                (0, true) => Ok("Saved.".into()),
                (0, false) => Ok("All right, I won't save it.".into()),
                _ => Err(Unanswerable::NothingToAnswer),
            }
        }

        async fn decide(
            &self,
            _who: &str,
            _speaker: Option<&str>,
            id: i64,
            approval: &str,
            decision: Decision,
            _device: Option<&str>,
        ) -> Result<String, Undecidable> {
            match (id, approval, decision) {
                (1, "a1", Decision::Once) => Ok("Done.".into()),
                (1, "a1", Decision::Deny) => Ok("All right, I didn't.".into()),
                (1, "mail", Decision::Conversation) => Err(Undecidable::OnceOnly),
                (1, "gone", _) => Err(Undecidable::NotWaiting),
                (1, _, _) => Err(Undecidable::NoSuchApproval),
                _ => Err(Undecidable::NoSuchConversation),
            }
        }

        async fn delete(&self, who: &str, _speaker: Option<&str>, id: i64) -> bool {
            let mut all = self.conversations.lock().unwrap();
            let before = all.len();
            all.retain(|(w, c)| !(w == who && c.id == id));
            all.len() != before
        }

        async fn login_added(
            &self,
            _who: &str,
            _speaker: Option<&str>,
            id: i64,
            request: &str,
            login: i64,
        ) -> Result<String, NotAdded> {
            self.added.lock().unwrap().push((id, request.into(), login));
            match request {
                "gone" => Err(NotAdded::NotWaiting),
                "nobody" => Err(NotAdded::NoSuchRequest),
                _ => Ok("Saved.".into()),
            }
        }

        async fn code_entered(
            &self,
            _who: &str,
            _speaker: Option<&str>,
            id: i64,
            request: &str,
            code: niles_logins::Secret,
        ) -> Result<String, NotEntered> {
            self.codes
                .lock()
                .unwrap()
                .push((id, request.into(), code.expose().to_string()));
            match (id, request) {
                (1, "gone") => Err(NotEntered::NotWaiting),
                (1, "nobody") => Err(NotEntered::NoSuchRequest),
                (1, _) => Ok("Entered a code".into()),
                _ => Err(NotEntered::NoSuchConversation),
            }
        }

        async fn transcribe(&self, audio: Vec<u8>, filename: &str) -> Result<String, String> {
            Ok(format!("{} bytes of {filename}", audio.len()))
        }
    }

    fn app(chat: Option<Arc<dyn Chat>>) -> axum::Router {
        router(
            AppState::new(
                Arc::new(DeviceRegistry::new()),
                Arc::new(NoopPublisher) as Arc<dyn DevicePublisher>,
                Arc::new(niles_mqtt::CommandRouter::z2m_only("zigbee2mqtt")),
                EventBus::default(),
            )
            .with_chat(chat),
        )
    }

    async fn send(app: &axum::Router, method: &str, body: Option<Value>) -> (StatusCode, Value) {
        call(app, method, "/chat", body).await
    }

    async fn call(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn stop_ends_a_running_turn_and_keeps_nothing_of_it() {
        let app = app(Some(Arc::new(Echo::default())));
        let running = {
            let app = app.clone();
            tokio::spawn(async move {
                send(&app, "POST", Some(json!({ "text": "think forever" }))).await
            })
        };
        // Until the turn has begun, there is nothing to stop.
        let mut stopped = 0;
        for _ in 0..100 {
            let (status, body) = call(&app, "POST", "/chat/stop", None).await;
            assert_eq!(status, StatusCode::OK);
            stopped = body["stopped"].as_u64().unwrap();
            if stopped > 0 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(stopped, 1);
        let (status, body) = running.await.unwrap();
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["error"], "stopped");
        let (_, list) = call(&app, "GET", "/chat/conversations", None).await;
        assert_eq!(list, json!([]));
    }

    #[tokio::test]
    async fn stop_with_nothing_running_stops_nothing() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = call(&app, "POST", "/chat/stop", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["stopped"], 0);
    }

    #[tokio::test]
    async fn an_approval_is_answered_with_its_decision() {
        let app = app(Some(Arc::new(Echo::default())));
        let decide = |approval: &str, decision: &str| {
            let app = app.clone();
            let uri = format!("/chat/conversations/1/approvals/{approval}");
            let body = json!({ "decision": decision });
            async move { call(&app, "POST", &uri, Some(body)).await }
        };
        let (status, body) = decide("a1", "once").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["reply"], "Done.");
        assert_eq!(decide("gone", "once").await.0, StatusCode::CONFLICT);
        assert_eq!(
            decide("mail", "conversation").await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(decide("nope", "deny").await.0, StatusCode::NOT_FOUND);
        assert_eq!(
            decide("a1", "maybe").await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }

    #[tokio::test]
    async fn answers_into_a_conversation_that_can_be_read_back() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, reply) = send(&app, "POST", Some(json!({ "text": " hello " }))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["reply"], "you said hello");
        let id = reply["conversation_id"].as_i64().unwrap();

        let (_, more) = send(
            &app,
            "POST",
            Some(json!({ "text": "and again", "conversation_id": id })),
        )
        .await;
        assert_eq!(more["conversation_id"], id);
        let (_, fresh) = send(&app, "POST", Some(json!({ "text": "new", "new": true }))).await;
        assert_ne!(fresh["conversation_id"], id);

        let (_, list) = call(&app, "GET", "/chat/conversations", None).await;
        assert_eq!(list.as_array().unwrap().len(), 2);
        let (_, one) = call(&app, "GET", &format!("/chat/conversations/{id}"), None).await;
        assert_eq!(one["turns"][1]["said"], "and again");
        // The read-back's sentence and the rule in full go to the app;
        // the rule a tap saves does not.
        assert_eq!(
            one["turns"][0]["proposal"]["sentence"],
            "When it is dark, turn on the porch."
        );
        assert!(
            one["turns"][0]["proposal"]["in_full"]
                .as_str()
                .unwrap()
                .contains("Turn on the porch lights")
        );
        assert!(one["turns"][0]["proposal"].get("rule").is_none());

        let (status, _) = call(&app, "DELETE", &format!("/chat/conversations/{id}"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (status, _) = call(&app, "GET", &format!("/chat/conversations/{id}"), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_conversation_is_pinned_and_unpinned() {
        let app = app(Some(Arc::new(Echo::default())));
        let (_, reply) = send(&app, "POST", Some(json!({ "text": "hello" }))).await;
        let id = reply["conversation_id"].as_i64().unwrap();
        let pin = format!("/chat/conversations/{id}/pin");

        let (status, _) = call(&app, "PUT", &pin, None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, list) = call(&app, "GET", "/chat/conversations", None).await;
        assert!(list[0]["pinned_at"].is_string(), "{list}");

        let (status, _) = call(&app, "DELETE", &pin, None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, list) = call(&app, "GET", "/chat/conversations", None).await;
        assert!(list[0]["pinned_at"].is_null(), "{list}");
    }

    #[tokio::test]
    async fn pinning_a_conversation_that_is_not_theirs_is_not_found() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, _) = call(&app, "PUT", "/chat/conversations/99/pin", None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = call(&app, "DELETE", "/chat/conversations/99/pin", None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_conversation_is_renamed_and_an_empty_name_gives_the_automatic_one_back() {
        let app = app(Some(Arc::new(Echo::default())));
        let (_, reply) = send(&app, "POST", Some(json!({ "text": "hello" }))).await;
        let id = reply["conversation_id"].as_i64().unwrap();
        let title = format!("/chat/conversations/{id}/title");

        let (status, _) = call(
            &app,
            "PUT",
            &title,
            Some(json!({ "title": "  Greetings " })),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, list) = call(&app, "GET", "/chat/conversations", None).await;
        assert_eq!(list[0]["title"], "Greetings");

        let (status, _) = call(&app, "PUT", &title, Some(json!({ "title": "   " }))).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, list) = call(&app, "GET", "/chat/conversations", None).await;
        assert_eq!(list[0]["title"], "hello");
    }

    #[tokio::test]
    async fn renaming_a_conversation_that_is_not_theirs_is_not_found() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, _) = call(
            &app,
            "PUT",
            "/chat/conversations/99/title",
            Some(json!({ "title": "Mine" })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_name_longer_than_sixty_characters_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let (_, reply) = send(&app, "POST", Some(json!({ "text": "hello" }))).await;
        let id = reply["conversation_id"].as_i64().unwrap();
        let title = format!("/chat/conversations/{id}/title");

        let (status, _) = call(
            &app,
            "PUT",
            &title,
            Some(json!({ "title": "é".repeat(61) })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _) = call(
            &app,
            "PUT",
            &title,
            Some(json!({ "title": "é".repeat(60) })),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (status, _) = call(&app, "PUT", &title, Some(json!({ "name": "x" }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn a_read_back_is_answered_from_its_button() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/proposal",
            Some(json!({ "turn": 0, "save": true })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["reply"], "Saved.");
        let (status, _) = call(
            &app,
            "POST",
            "/chat/conversations/1/proposal",
            Some(json!({ "turn": 3, "save": true })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_login_added_from_its_card_reaches_the_chat_as_its_id_alone() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/login-requests/r1",
            Some(json!({ "login": 7 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["reply"], "Saved.");
        assert_eq!(*echo.added.lock().unwrap(), vec![(1, "r1".to_string(), 7)]);
    }

    #[tokio::test]
    async fn a_card_already_answered_is_a_conflict() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/login-requests/gone",
            Some(json!({ "login": 7 })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "a login was already added from that card");
    }

    #[tokio::test]
    async fn an_unknown_card_is_not_found() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/login-requests/nobody",
            Some(json!({ "login": 7 })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "no such login request");
    }

    #[tokio::test]
    async fn a_code_from_its_card_reaches_the_chat_and_the_answer_holds_none_of_it() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/code-requests/c1",
            Some(json!({ "code": " 493 817 " })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["reply"], "Entered a code");
        let answered = body.to_string();
        assert!(
            !answered.contains("493817"),
            "the answer holds no part of the code: {answered}"
        );
        assert_eq!(
            *echo.codes.lock().unwrap(),
            vec![(1, "c1".to_string(), "493817".to_string())],
            "the normalised code reached the chat and nothing else"
        );
    }

    #[tokio::test]
    async fn a_code_that_isnt_one_is_refused_without_echoing_it() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/code-requests/c1",
            Some(json!({ "code": "12;34<script>" })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let said = body.to_string();
        assert!(!said.contains("12;34"), "{said}");
        assert!(!said.contains("script"), "{said}");
        assert!(echo.codes.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_body_that_doesnt_read_is_refused_without_echoing_it() {
        let app = app(Some(Arc::new(Echo::default())));
        for body in [json!({ "code": 493817 }), json!({ "nope": "x" })] {
            let (status, answered) = call(
                &app,
                "POST",
                "/chat/conversations/1/code-requests/c1",
                Some(body.clone()),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            let said = answered.to_string();
            assert!(!said.contains("493817"), "{said}");
            assert!(!said.contains('x'), "{said}");
        }
    }

    #[tokio::test]
    async fn the_code_cards_refusals_have_their_statuses() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/7/code-requests/c1",
            Some(json!({ "code": "493817" })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "no such conversation");

        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/code-requests/nobody",
            Some(json!({ "code": "493817" })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "no such code request");

        let (status, body) = call(
            &app,
            "POST",
            "/chat/conversations/1/code-requests/gone",
            Some(json!({ "code": "493817" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(
            body["error"],
            "that card is no longer waiting: a code was entered, or it lapsed"
        );
    }

    #[test]
    fn not_entered_maps_each_why_to_a_status() {
        let cases = [
            (NotEntered::NoSuchConversation, StatusCode::NOT_FOUND),
            (NotEntered::NoSuchRequest, StatusCode::NOT_FOUND),
            (NotEntered::NotWaiting, StatusCode::CONFLICT),
        ];
        for (why, status) in cases {
            let (got, body) = not_entered(why);
            assert_eq!(got, status);
            assert!(body.0["error"].is_string(), "{body:?}");
        }
    }

    #[test]
    fn not_added_maps_each_why_to_a_status() {
        let cases = [
            (NotAdded::NoSuchConversation, StatusCode::NOT_FOUND),
            (NotAdded::NoSuchRequest, StatusCode::NOT_FOUND),
            (NotAdded::NotWaiting, StatusCode::CONFLICT),
            (NotAdded::NoSuchLogin, StatusCode::NOT_FOUND),
            (NotAdded::OtherSite, StatusCode::UNPROCESSABLE_ENTITY),
            (NotAdded::Unavailable, StatusCode::SERVICE_UNAVAILABLE),
        ];
        for (why, status) in cases {
            let (got, body) = not_added(why);
            assert_eq!(got, status);
            assert!(body.0["error"].is_string(), "{body:?}");
        }
    }

    #[tokio::test]
    async fn an_empty_message_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = send(&app, "POST", Some(json!({ "text": "   " }))).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body["error"].is_string());
    }

    #[tokio::test]
    async fn a_pasted_document_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let long = "word ".repeat(1_000);
        let (status, _) = send(&app, "POST", Some(json!({ "text": long }))).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    async fn dictate(
        app: &axum::Router,
        content_type: &str,
        audio: Vec<u8>,
    ) -> (StatusCode, Value) {
        let request = Request::builder()
            .method("POST")
            .uri("/chat/dictation")
            .header("content-type", content_type)
            .body(Body::from(audio))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn dictation_names_the_format_it_was_recorded_in() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = dictate(&app, "audio/mp4", vec![0; 10]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["text"], "10 bytes of dictation.mp4");
        let (_, body) = dictate(&app, "audio/webm;codecs=opus", vec![0; 3]).await;
        assert_eq!(body["text"], "3 bytes of dictation.webm");
    }

    #[tokio::test]
    async fn dictation_takes_more_than_the_default_body_limit() {
        // axum refuses bodies over 2 MB unless told otherwise, and a
        // phone recording at a high bitrate gets there in a minute.
        let app = app(Some(Arc::new(Echo::default())));
        let (status, _) = dictate(&app, "audio/mp4", vec![0; 3 * 1024 * 1024]).await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn an_empty_recording_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, _) = dictate(&app, "audio/webm", Vec::new()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn without_a_chat_it_says_so() {
        let app = app(None);
        let (status, _) = call(&app, "GET", "/chat/conversations", None).await;
        assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
    }

    // A real JPEG, tiny; its SOF0 dimensions patched when a test wants
    // a header the decoder will refuse.
    fn jpeg(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let image = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            2,
            2,
            image::Rgba([9, 9, 9, 255]),
        ));
        image::codecs::jpeg::JpegEncoder::new(&mut bytes)
            .encode_image(&image)
            .unwrap();
        if (width, height) != (2, 2) {
            let i = bytes.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
            // SOF0: length, precision, height, width — two bytes each.
            bytes[i + 5..i + 7].copy_from_slice(&(height as u16).to_be_bytes());
            bytes[i + 7..i + 9].copy_from_slice(&(width as u16).to_be_bytes());
        }
        bytes
    }

    /// `(name, filename, bytes)` parts as one multipart body.
    fn multipart(parts: &[(&str, Option<&str>, &[u8])]) -> (String, Vec<u8>) {
        let boundary = "niles-test-boundary";
        let mut body = Vec::new();
        for (name, filename, bytes) in parts {
            body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
            let disposition = match filename {
                Some(f) => {
                    format!("Content-Disposition: form-data; name=\"{name}\"; filename=\"{f}\"")
                }
                None => format!("Content-Disposition: form-data; name=\"{name}\""),
            };
            body.extend_from_slice(disposition.as_bytes());
            body.extend_from_slice(b"\r\n\r\n");
            body.extend_from_slice(bytes);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        (format!("multipart/form-data; boundary={boundary}"), body)
    }

    async fn send_files(
        app: &axum::Router,
        parts: &[(&str, Option<&str>, &[u8])],
    ) -> (StatusCode, Value) {
        let (content_type, body) = multipart(parts);
        let request = Request::builder()
            .method("POST")
            .uri("/chat")
            .header("content-type", content_type)
            .body(Body::from(body))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// One attachment GET, with its headers: the body is bytes, not
    /// JSON.
    async fn fetch_attachment(app: &axum::Router, uri: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
        let request = Request::builder()
            .method("GET")
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, headers, bytes.to_vec())
    }

    #[tokio::test]
    async fn a_message_with_a_picture_is_answered() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let (status, reply) = send_files(
            &app,
            &[
                ("text", None, b"what is this"),
                ("files", Some("plant.jpg"), &jpeg(2, 2)),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["reply"], "you said what is this");
        let uploads = echo.uploads.lock().unwrap();
        assert_eq!(uploads.len(), 1);
        assert_eq!(uploads[0].kind, AttachmentKind::Image);
        assert_eq!(uploads[0].mime, "image/jpeg");
        assert_eq!(uploads[0].name, "plant.jpg");
        assert_eq!(uploads[0].width, Some(2));
        assert_eq!(uploads[0].height, Some(2));
    }

    #[tokio::test]
    async fn a_pdf_is_kept_byte_for_byte() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let pdf = b"%PDF-1.7\nfake but well-formed\n%%EOF";
        let (status, _) = send_files(
            &app,
            &[
                ("text", None, b"file this"),
                ("files", Some("ticket.pdf"), pdf),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let uploads = echo.uploads.lock().unwrap();
        assert_eq!(uploads.len(), 1);
        assert_eq!(uploads[0].kind, AttachmentKind::Pdf);
        assert_eq!(uploads[0].mime, "application/pdf");
        assert_eq!(uploads[0].bytes, pdf.to_vec());
        assert_eq!(uploads[0].width, None);
    }

    #[tokio::test]
    async fn a_picture_on_its_own_is_a_message() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, reply) = send_files(&app, &[("files", Some("p.jpg"), &jpeg(2, 2))]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["reply"], "you said ");
    }

    #[tokio::test]
    async fn a_sixth_file_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let pic = jpeg(2, 2);
        let mut parts: Vec<(&str, Option<&str>, &[u8])> = vec![("text", None, b"look at these")];
        for _ in 0..6 {
            parts.push(("files", Some("p.jpg"), &pic));
        }
        let (status, body) = send_files(&app, &parts).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(
            body["error"]
                .as_str()
                .unwrap()
                .contains("Five files at most")
        );
    }

    #[tokio::test]
    async fn a_file_over_ten_megabytes_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let big = vec![0u8; 11 * 1024 * 1024];
        let (status, body) = send_files(
            &app,
            &[("text", None, b"look"), ("files", Some("big.jpg"), &big)],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let error = body["error"].as_str().unwrap();
        assert!(error.contains("10 MB"), "{error}");
        assert!(error.contains("big.jpg"), "{error}");
    }

    #[tokio::test]
    async fn a_picture_header_claiming_a_huge_size_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let bomb = jpeg(20_000, 20_000);
        let (status, body) = send_files(
            &app,
            &[("text", None, b"look"), ("files", Some("bomb.jpg"), &bomb)],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body["error"].as_str().unwrap().contains("smaller picture"));
    }

    #[tokio::test]
    async fn a_file_that_is_not_a_picture_or_pdf_is_refused() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = send_files(
            &app,
            &[
                ("text", None, b"look"),
                ("files", Some("page.html"), b"<html><body>hi</body></html>"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(
            body["error"]
                .as_str()
                .unwrap()
                .contains("not a JPEG, PNG, WebP, GIF or PDF")
        );
    }

    #[tokio::test]
    async fn a_heic_photo_is_refused_with_what_to_change() {
        let app = app(Some(Arc::new(Echo::default())));
        let mut heic = Vec::new();
        heic.extend_from_slice(&24u32.to_be_bytes());
        heic.extend_from_slice(b"ftypheic");
        heic.extend_from_slice(&0u32.to_be_bytes());
        heic.extend_from_slice(b"heicmif1");
        let (status, body) = send_files(
            &app,
            &[
                ("text", None, b"look"),
                ("files", Some("photo.heic"), &heic),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let error = body["error"].as_str().unwrap();
        assert!(error.contains("HEIC"), "{error}");
        assert!(error.contains("Most Compatible"), "{error}");
    }

    #[tokio::test]
    async fn conversation_id_and_new_are_read_off_the_form() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let (status, _) = send_files(
            &app,
            &[
                ("text", None, b"hello"),
                ("conversation_id", None, b"7"),
                ("files", Some("p.jpg"), &jpeg(2, 2)),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(*echo.last_where.lock().unwrap(), Some(Where::Continue(7)));

        let (status, _) =
            send_files(&app, &[("text", None, b"hello"), ("new", None, b"true")]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(*echo.last_where.lock().unwrap(), Some(Where::New));
    }

    #[tokio::test]
    async fn a_multipart_conversation_id_that_is_not_a_number_is_a_422() {
        let app = app(Some(Arc::new(Echo::default())));
        let (status, body) = send_files(
            &app,
            &[("text", None, b"hello"), ("conversation_id", None, b"soon")],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["error"], "conversation_id must be a number");
    }

    #[tokio::test]
    async fn a_field_the_app_does_not_know_yet_is_skipped() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let (status, reply) = send_files(
            &app,
            &[
                ("text", None, b"hello"),
                ("future-thing", None, b"whatever"),
                ("files", Some("p.jpg"), &jpeg(2, 2)),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["reply"], "you said hello");
        assert_eq!(echo.uploads.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn a_json_body_is_answered_as_before() {
        let echo = Arc::new(Echo::default());
        let app = app(Some(echo.clone()));
        let (status, reply) = send(&app, "POST", Some(json!({ "text": "hello" }))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["reply"], "you said hello");
        assert!(echo.uploads.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn an_attachment_is_served_to_its_owner_with_picture_headers() {
        let echo = Arc::new(Echo::default());
        *echo.served.lock().unwrap() = Some(Served {
            kind: AttachmentKind::Image,
            mime: "image/jpeg".into(),
            name: "the plant.jpg".into(),
            bytes: vec![1, 2, 3],
        });
        *echo.served_for.lock().unwrap() = Some((1, 7));
        let app = app(Some(echo));
        let (status, headers, bytes) =
            fetch_attachment(&app, "/chat/conversations/1/attachments/7").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(bytes, vec![1, 2, 3]);
        assert_eq!(headers["content-type"], "image/jpeg");
        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert_eq!(
            headers["content-security-policy"],
            "default-src 'none'; sandbox"
        );
        assert_eq!(
            headers["cache-control"],
            "private, max-age=31536000, immutable"
        );
        assert_eq!(headers["cross-origin-resource-policy"], "same-origin");
        // The name is percent-encoded in the disposition, so a quote or
        // a space in it cannot split or mangle the header.
        let disposition = headers["content-disposition"].to_str().unwrap();
        assert!(disposition.starts_with("inline;"));
        assert!(disposition.contains("the%20plant.jpg"), "{disposition}");
    }

    #[tokio::test]
    async fn a_pdf_is_served_as_a_pdf_with_the_same_headers() {
        let echo = Arc::new(Echo::default());
        *echo.served.lock().unwrap() = Some(Served {
            kind: AttachmentKind::Pdf,
            mime: "application/pdf".into(),
            name: "ticket.pdf".into(),
            bytes: b"%PDF-1.7".to_vec(),
        });
        *echo.served_for.lock().unwrap() = Some((1, 3));
        let app = app(Some(echo));
        let (status, headers, bytes) =
            fetch_attachment(&app, "/chat/conversations/1/attachments/3").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["content-type"], "application/pdf");
        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert_eq!(bytes, b"%PDF-1.7".to_vec());
        assert!(
            headers["content-disposition"]
                .to_str()
                .unwrap()
                .starts_with("inline;")
        );
    }

    #[tokio::test]
    async fn an_attachment_is_not_found_under_another_conversation_or_another_person() {
        let echo = Arc::new(Echo::default());
        *echo.served.lock().unwrap() = Some(Served {
            kind: AttachmentKind::Image,
            mime: "image/jpeg".into(),
            name: "a.jpg".into(),
            bytes: vec![1],
        });
        *echo.served_for.lock().unwrap() = Some((1, 7));
        let app = app(Some(echo));
        // The stub only owns conversation 1: another of its own
        // conversations, and the wrong id entirely, are both 404.
        let (status, _, _) = fetch_attachment(&app, "/chat/conversations/2/attachments/7").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _, _) = fetch_attachment(&app, "/chat/conversations/1/attachments/8").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn a_turn_with_attachments_round_trips_and_one_without_omits_them() {
        let mut kept = turn("look at this");
        kept.attachments = vec![Attachment {
            id: 3,
            kind: AttachmentKind::Image,
            name: "plant.jpg".into(),
            size: 1234,
            width: Some(1600),
            height: Some(1200),
        }];
        let json = serde_json::to_string(&kept).unwrap();
        let back: Turn = serde_json::from_str(&json).unwrap();
        assert_eq!(kept, back);

        let bare = serde_json::to_string(&turn("just words")).unwrap();
        assert!(!bare.contains("attachments"), "{bare}");
    }

    #[test]
    fn a_turn_without_a_login_request_serialises_without_one() {
        let json = serde_json::to_string(&turn("just words")).unwrap();
        let kept: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(kept.get("login_request").is_none(), "{json}");

        // A turn kept before the card existed has no key, and reads
        // back with none.
        let old = r#"{
            "at": "2026-11-01T12:00:00Z",
            "said": "hello",
            "reply": "hi",
            "via": "app"
        }"#;
        let back: Turn = serde_json::from_str(old).unwrap();
        assert_eq!(back.login_request, None);
    }

    #[test]
    fn a_turn_without_a_code_request_serialises_without_one() {
        let json = serde_json::to_string(&turn("just words")).unwrap();
        let kept: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(kept.get("code_request").is_none(), "{json}");

        // A turn kept before the card existed has no key, and reads
        // back with none.
        let old = r#"{
            "at": "2026-11-01T12:00:00Z",
            "said": "hello",
            "reply": "hi",
            "via": "app"
        }"#;
        let back: Turn = serde_json::from_str(old).unwrap();
        assert_eq!(back.code_request, None);
    }
}
