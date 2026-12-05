//! Every conversation with Niles, spoken or typed, kept for the person
//! who had it, so the app's chat shows what was said to a satellite as
//! well as what was typed — and nobody else's.
//!
//! A conversation ends when nobody has said anything for a few minutes;
//! the next turn starts a new one. A spoken turn is somebody's only when
//! the voice was recognised: what an unknown voice said belongs to no
//! one's chat.

use niles_api::chat::{
    ApprovalCard, CodeRequest, CodeRequestStatus, Conversation, LoginRequest, LoginRequestStatus,
    Summary, TITLE_CHARS, Turn, Where,
};
use niles_db::PostgresConversationLog;

/// How long a conversation waits for its next turn.
const GAP_SECONDS: i64 = 5 * 60;

pub(crate) struct ChatLog {
    table: PostgresConversationLog,
    /// One write at a time: two turns arriving together would each find
    /// no conversation going and start one apiece.
    order: tokio::sync::Mutex<()>,
}

/// Whose conversations these are. The voice an address is linked to,
/// when it is, so a spoken turn and a typed one meet in the same chat.
/// The training data is kept under the same key.
pub(crate) fn person(speaker: Option<&str>, email: &str) -> String {
    niles_training::person_key(speaker, email)
}

impl ChatLog {
    pub(crate) fn new(table: PostgresConversationLog) -> Self {
        Self {
            table,
            order: tokio::sync::Mutex::new(()),
        }
    }

    /// The conversation `into` names, with its turns: `None` for one yet
    /// to be started. An id that is not theirs is an error, not a new
    /// conversation — a reply meant for one must not land in another.
    pub(crate) async fn target(
        &self,
        person: &str,
        into: Where,
    ) -> Result<Option<(i64, Vec<Turn>)>, String> {
        let id = match into {
            Where::New => return Ok(None),
            Where::Continue(id) => id,
            Where::Latest => match self.table.active(person, GAP_SECONDS).await? {
                Some(id) => id,
                None => return Ok(None),
            },
        };
        match self.conversation(person, id).await? {
            Some(c) => Ok(Some((id, c.turns))),
            None => Err("no such conversation".into()),
        }
    }

    /// Add `turn` to conversation `into`, or to a new one. Answers which
    /// it went into.
    pub(crate) async fn record(
        &self,
        person: &str,
        into: Option<i64>,
        turn: &Turn,
    ) -> Result<Option<i64>, String> {
        let json = serde_json::to_string(turn).map_err(|e| e.to_string())?;
        let spoken = turn.via == "voice";
        let _order = self.order.lock().await;
        self.table
            .append(person, into, &title(&turn.said), &json, spoken)
            .await
    }

    /// A spoken turn: into the conversation going on, or a new one.
    /// Answers which, so a card asked for aloud knows where it is.
    pub(crate) async fn record_spoken(&self, person: &str, turn: &Turn) -> Option<i64> {
        let _order = self.order.lock().await;
        let outcome = async {
            let into = self.table.active(person, GAP_SECONDS).await?;
            let json = serde_json::to_string(turn).map_err(|e| e.to_string())?;
            self.table
                .append(person, into, &title(&turn.said), &json, true)
                .await
        }
        .await;
        outcome.unwrap_or_else(|e| {
            tracing::warn!("[chat-log] a spoken turn was not kept: {e}");
            None
        })
    }

    pub(crate) async fn list(&self, person: &str) -> Result<Vec<Summary>, String> {
        Ok(self
            .table
            .list(person)
            .await?
            .into_iter()
            .map(|r| Summary {
                id: r.id,
                title: r.title,
                started_at: r.started_at,
                last_at: r.last_at,
                turns: r.turns,
                spoken: r.spoken,
                pinned_at: r.pinned_at,
            })
            .collect())
    }

    pub(crate) async fn conversation(
        &self,
        person: &str,
        id: i64,
    ) -> Result<Option<Conversation>, String> {
        let Some((row, turns)) = self.table.get(person, id).await? else {
            return Ok(None);
        };
        let turns: Vec<Turn> = serde_json::from_str(&turns)
            .map_err(|e| format!("conversation {id} would not parse: {e}"))?;
        Ok(Some(Conversation {
            id: row.id,
            title: row.title,
            started_at: row.started_at,
            last_at: row.last_at,
            turns,
        }))
    }

    pub(crate) async fn delete(&self, person: &str, id: i64) -> Result<bool, String> {
        self.table.delete(person, id).await
    }

    pub(crate) async fn pin(
        &self,
        person: &str,
        id: i64,
        pin: niles_api::chat::Pin,
    ) -> Result<bool, String> {
        match pin {
            niles_api::chat::Pin::Pinned => self.table.pin(person, id).await,
            niles_api::chat::Pin::Unpinned => self.table.unpin(person, id).await,
        }
    }

    /// Name one of theirs. An empty `name` gives back the automatic one,
    /// made again from the conversation's first turn. False when there
    /// was none of theirs by that id.
    pub(crate) async fn rename(&self, person: &str, id: i64, name: &str) -> Result<bool, String> {
        if !name.is_empty() {
            return self.table.rename(person, id, name).await;
        }
        let Some(conversation) = self.conversation(person, id).await? else {
            return Ok(false);
        };
        let first = conversation.turns.first().map_or("", |t| t.said.as_str());
        self.table.rename(person, id, &title(first)).await
    }

    /// Keep one uploaded file, owned by `person` from the moment it is
    /// stored. Answers the row id; `bind` ties it to its turn later.
    pub(crate) async fn attach(
        &self,
        person: &str,
        upload: &niles_api::chat::Upload,
    ) -> Result<i64, String> {
        self.table
            .attach(
                person,
                upload.kind.as_str(),
                &upload.mime,
                &upload.name,
                &upload.bytes,
                match (upload.width, upload.height) {
                    (Some(w), Some(h)) => match (i32::try_from(w), i32::try_from(h)) {
                        (Ok(w), Ok(h)) => Some((w, h)),
                        _ => None,
                    },
                    _ => None,
                },
            )
            .await
    }

    /// Tie stored files to the conversation's most recent turn.
    pub(crate) async fn bind(
        &self,
        person: &str,
        ids: &[i64],
        conversation: i64,
    ) -> Result<(), String> {
        self.table.bind(person, ids, conversation).await
    }

    /// One attachment's bytes, when it is the person's, in that
    /// conversation. An unknown kind in the row is "no such
    /// attachment": Niles only ever writes the two it knows.
    pub(crate) async fn attachment(
        &self,
        person: &str,
        conversation: i64,
        id: i64,
    ) -> Result<Option<niles_api::chat::Served>, String> {
        let row = self.table.attachment(person, conversation, id).await?;
        Ok(row.and_then(|r| {
            let kind = niles_api::chat::AttachmentKind::parse(&r.kind)?;
            Some(niles_api::chat::Served {
                kind,
                mime: r.mime,
                name: r.name,
                bytes: r.bytes,
            })
        }))
    }

    /// Put an answered card back where it was asked, saying what became
    /// of it.
    pub(crate) async fn update_approval(
        &self,
        person: &str,
        id: i64,
        card: &ApprovalCard,
    ) -> Result<(), String> {
        let _order = self.order.lock().await;
        let Some(conversation) = self.conversation(person, id).await? else {
            return Err("no such conversation".into());
        };
        let Some(turn) = conversation
            .turns
            .iter()
            .position(|t| t.approval.as_ref().is_some_and(|a| a.id == card.id))
        else {
            return Err(format!("no approval {} in conversation {id}", card.id));
        };
        let json = serde_json::to_string(card).map_err(|e| e.to_string())?;
        self.table
            .set_turn_field(person, id, turn, "approval", &json)
            .await
            .map(|_| ())
    }

    /// Mark a turn's add-login card added, saying which login answered
    /// it. False when the card is already answered, so two adds from one
    /// card start one turn.
    pub(crate) async fn claim_login_request(
        &self,
        person: &str,
        id: i64,
        card: &LoginRequest,
    ) -> Result<bool, String> {
        let _order = self.order.lock().await;
        let Some(conversation) = self.conversation(person, id).await? else {
            return Err("no such conversation".into());
        };
        let Some(turn) = waiting_request(&conversation.turns, &card.id) else {
            return Ok(false);
        };
        let json = serde_json::to_string(card).map_err(|e| e.to_string())?;
        self.table
            .set_turn_field(person, id, turn, "login_request", &json)
            .await
    }

    /// Mark a turn's code card answered or lapsed. False when the card
    /// is already answered, so two codes from one card start one turn.
    pub(crate) async fn claim_code_request(
        &self,
        person: &str,
        id: i64,
        card: &CodeRequest,
    ) -> Result<bool, String> {
        let _order = self.order.lock().await;
        let Some(conversation) = self.conversation(person, id).await? else {
            return Err("no such conversation".into());
        };
        let Some(turn) = waiting_code(&conversation.turns, &card.id) else {
            return Ok(false);
        };
        let json = serde_json::to_string(card).map_err(|e| e.to_string())?;
        self.table
            .set_turn_field(person, id, turn, "code_request", &json)
            .await
    }
}

/// The index of the turn whose add-login card is still waiting on `id`.
pub(crate) fn waiting_request(turns: &[Turn], id: &str) -> Option<usize> {
    turns.iter().position(|t| {
        t.login_request
            .as_ref()
            .is_some_and(|card| card.id == id && card.status == LoginRequestStatus::Waiting)
    })
}

/// The index of the turn whose code card is still waiting on `id`.
pub(crate) fn waiting_code(turns: &[Turn], id: &str) -> Option<usize> {
    turns.iter().position(|t| {
        t.code_request
            .as_ref()
            .is_some_and(|card| card.id == id && card.status == CodeRequestStatus::Waiting)
    })
}

/// The first thing said, cut at a word if it runs long.
fn title(said: &str) -> String {
    let said = said.trim();
    if said.chars().count() <= TITLE_CHARS {
        return said.to_string();
    }
    let cut: String = said.chars().take(TITLE_CHARS).collect();
    let cut = match cut.rfind(' ') {
        Some(space) if space > TITLE_CHARS / 2 => &cut[..space],
        _ => cut.as_str(),
    };
    format!("{}…", cut.trim_end_matches([',', '.', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_and_the_address_linked_to_it_are_the_same_person() {
        assert_eq!(
            person(Some("majse"), "majse@example.com"),
            person(Some("majse"), "someone-else@example.com")
        );
        assert_ne!(
            person(None, "mark@example.com"),
            person(None, "majse@example.com")
        );
    }

    #[test]
    fn a_waiting_login_request_is_found_once() {
        let card = |id: &str, status: LoginRequestStatus| Turn {
            at: chrono::Utc::now(),
            said: String::new(),
            reply: String::new(),
            via: "app".into(),
            room: None,
            by: None,
            proposal: None,
            approval: None,
            login_request: Some(LoginRequest {
                id: id.into(),
                label: "Shop".into(),
                site: "https://shop.example".into(),
                status,
                login: None,
            }),
            code_request: None,
            handoff: None,
            artifacts: Vec::new(),
            attachments: Vec::new(),
        };
        let turns = vec![
            card("r1", LoginRequestStatus::Waiting),
            card("r2", LoginRequestStatus::Added),
        ];
        assert_eq!(waiting_request(&turns, "r1"), Some(0));
        assert_eq!(waiting_request(&turns, "r2"), None, "already answered");
        assert_eq!(waiting_request(&turns, "r3"), None, "no such card");
    }

    #[test]
    fn a_waiting_code_request_is_found_once() {
        let card = |id: &str, status: CodeRequestStatus| Turn {
            at: chrono::Utc::now(),
            said: String::new(),
            reply: String::new(),
            via: "app".into(),
            room: None,
            by: None,
            proposal: None,
            approval: None,
            login_request: None,
            code_request: Some(CodeRequest {
                id: id.into(),
                label: "Shop".into(),
                site: "https://shop.example".into(),
                status,
            }),
            handoff: None,
            artifacts: Vec::new(),
            attachments: Vec::new(),
        };
        let turns = vec![
            card("c1", CodeRequestStatus::Waiting),
            card("c2", CodeRequestStatus::Entered),
        ];
        assert_eq!(waiting_code(&turns, "c1"), Some(0));
        assert_eq!(waiting_code(&turns, "c2"), None, "already answered");
        assert_eq!(waiting_code(&turns, "c3"), None, "no such card");
    }

    #[test]
    fn a_short_first_line_is_the_title_as_said() {
        assert_eq!(title("  turn on the lights "), "turn on the lights");
    }

    #[test]
    fn a_long_first_line_is_cut_at_a_word() {
        let t = title(
            "every weekday at half past six turn on the bedroom light and then the kitchen one too",
        );
        assert!(t.ends_with('…'), "{t}");
        assert!(t.chars().count() <= TITLE_CHARS + 1, "{t}");
        assert!(!t.contains("kitch"), "{t}");
    }
}
