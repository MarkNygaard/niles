//! The chat turns running now, so the person who sent one can stop it.
//!
//! A turn runs inside its `POST /chat` request, so the app hanging up
//! already drops it, and with it the assistant's process. That relies on
//! every proxy between the phone and Niles passing the hang-up on, which
//! nothing promises; `POST /chat/stop` says it outright.

use crate::chat::{Failure, failed};
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::watch;

/// Each person's turns in flight, by an id of their own: one per tab
/// they are sending from.
#[derive(Default)]
pub struct Running {
    turns: Mutex<HashMap<String, HashMap<u64, watch::Sender<bool>>>>,
    next: AtomicU64,
}

/// A turn while it runs. Dropping it, however the turn ends, takes it
/// off the list.
pub struct Turn<'a> {
    running: &'a Running,
    person: String,
    id: u64,
    stopped: watch::Receiver<bool>,
}

impl Running {
    /// `person` has started a turn.
    pub fn begin(&self, person: &str) -> Turn<'_> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = watch::channel(false);
        self.turns
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(person.to_string())
            .or_default()
            .insert(id, tx);
        Turn {
            running: self,
            person: person.to_string(),
            id,
            stopped: rx,
        }
    }

    /// Stop every turn of `person`'s. How many there were.
    pub fn stop(&self, person: &str) -> usize {
        let turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
        let Some(theirs) = turns.get(person) else {
            return 0;
        };
        for tx in theirs.values() {
            // A turn that has just ended has no receiver left; nothing
            // to stop then.
            let _ = tx.send(true);
        }
        theirs.len()
    }
}

impl Turn<'_> {
    /// Resolves once the turn is stopped; never otherwise.
    pub async fn stopped(&mut self) {
        // Err only when the sender is gone, which `Drop` below is the only
        // way to do: then this turn is over and nobody is waiting.
        if self.stopped.wait_for(|stop| *stop).await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut turns = self.running.turns.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(theirs) = turns.get_mut(&self.person) {
            theirs.remove(&self.id);
            if theirs.is_empty() {
                turns.remove(&self.person);
            }
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Stopped {
    /// How many of their turns were running.
    pub stopped: usize,
}

/// `POST /chat/stop` — stop whatever the caller's chat is in the middle
/// of. Theirs only, by their session; nobody else's turn can be named.
pub async fn stop(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Stopped>, Failure> {
    let (who, _) = crate::chat::caller(&state, &headers);
    Ok(Json(Stopped {
        stopped: state.chat_turns.stop(&who),
    }))
}

/// What a stopped turn answers its own request with. The app that
/// stopped it has stopped listening; this is for anything else waiting.
pub fn stopped_failure() -> Failure {
    failed(StatusCode::CONFLICT, "stopped".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn stopping_ends_the_wait_of_that_persons_turn() {
        let running = Running::default();
        let mut turn = running.begin("mark@example.com");
        assert_eq!(running.stop("mark@example.com"), 1);
        tokio::time::timeout(Duration::from_secs(1), turn.stopped())
            .await
            .expect("stopped");
    }

    #[tokio::test]
    async fn another_persons_turn_runs_on() {
        let running = Running::default();
        let mut turn = running.begin("mark@example.com");
        assert_eq!(running.stop("majse@example.com"), 0);
        let waited = tokio::time::timeout(Duration::from_millis(50), turn.stopped()).await;
        assert!(waited.is_err(), "still running");
    }

    #[tokio::test]
    async fn a_finished_turn_leaves_nothing_to_stop() {
        let running = Running::default();
        drop(running.begin("mark@example.com"));
        assert_eq!(running.stop("mark@example.com"), 0);
    }

    #[tokio::test]
    async fn every_tab_of_theirs_stops() {
        let running = Running::default();
        let _one = running.begin("mark@example.com");
        let _two = running.begin("mark@example.com");
        assert_eq!(running.stop("mark@example.com"), 2);
    }
}
