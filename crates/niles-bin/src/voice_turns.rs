//! The voice turns running now, by the satellite they came from, so
//! "Niles, never mind" can stop the one before it.
//!
//! The satellite already cuts the old reply's audio when it is woken
//! over it; what kept going was the turn here, the assistant's thinking
//! and its tool calls with it. Aborting the turn's task drops all of
//! that: the assistant's process goes with `kill_on_drop`, and the room's
//! speakers come back up as its guards drop.
//!
//! By satellite, not by room: each wake is a new connection, so the
//! address's IP is what stays the same, and two satellites in one room
//! are rare enough not to reach across.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::task::AbortHandle;

#[derive(Default)]
pub(crate) struct VoiceTurns {
    turns: Mutex<HashMap<IpAddr, HashMap<u64, AbortHandle>>>,
    next: AtomicU64,
}

/// A turn's place on the list, taken off when the turn ends, however it
/// ends: finished, or aborted by the next one.
pub(crate) struct Running {
    turns: Arc<VoiceTurns>,
    satellite: IpAddr,
    pub(crate) id: u64,
}

impl VoiceTurns {
    /// A place for a turn from `satellite`, before its task exists: the
    /// task holds it, so it goes when the task does.
    pub(crate) fn place(self: &Arc<Self>, satellite: IpAddr) -> Running {
        Running {
            turns: self.clone(),
            satellite,
            id: self.next.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// The task for the turn at `place`, once spawned.
    pub(crate) fn started(&self, place: (IpAddr, u64), task: AbortHandle) {
        let (satellite, id) = place;
        // Done already (it heard nothing): nothing to keep.
        if task.is_finished() {
            return;
        }
        let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
        let theirs = turns.entry(satellite).or_default();
        // One that ended between its spawn and here missed its own
        // taking off; it goes now.
        theirs.retain(|_, t| !t.is_finished());
        theirs.insert(id, task);
    }

    /// Stop every turn from `satellite` but `me`. How many there were.
    pub(crate) fn stop_others(&self, satellite: IpAddr, me: u64) -> usize {
        let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
        let Some(theirs) = turns.get_mut(&satellite) else {
            return 0;
        };
        let others: Vec<u64> = theirs.keys().copied().filter(|id| *id != me).collect();
        let mut stopped = 0;
        for id in &others {
            if let Some(task) = theirs.remove(id)
                && !task.is_finished()
            {
                task.abort();
                stopped += 1;
            }
        }
        if theirs.is_empty() {
            turns.remove(&satellite);
        }
        stopped
    }

    fn end(&self, satellite: IpAddr, id: u64) {
        let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(theirs) = turns.get_mut(&satellite) {
            theirs.remove(&id);
            if theirs.is_empty() {
                turns.remove(&satellite);
            }
        }
    }
}

impl Running {
    pub(crate) fn key(&self) -> (IpAddr, u64) {
        (self.satellite, self.id)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.turns.end(self.satellite, self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const KITCHEN: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, 7));
    const HALL: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, 8));

    /// A turn that runs until stopped, as a slow answer does.
    fn thinking(turns: &Arc<VoiceTurns>, satellite: IpAddr) -> (u64, tokio::task::JoinHandle<()>) {
        let place = turns.place(satellite);
        let (key, id) = (place.key(), place.id);
        let task = tokio::spawn(async move {
            let _place = place;
            std::future::pending::<()>().await;
        });
        turns.started(key, task.abort_handle());
        (id, task)
    }

    #[tokio::test]
    async fn never_mind_stops_the_turn_before_it_from_that_satellite() {
        let turns = Arc::new(VoiceTurns::default());
        let (_, slow) = thinking(&turns, KITCHEN);
        let me = turns.place(KITCHEN);
        assert_eq!(turns.stop_others(KITCHEN, me.id), 1);
        let ended = tokio::time::timeout(Duration::from_secs(1), slow)
            .await
            .expect("ended");
        assert!(ended.unwrap_err().is_cancelled());
    }

    #[tokio::test]
    async fn another_satellites_turn_runs_on() {
        let turns = Arc::new(VoiceTurns::default());
        let (_, hall) = thinking(&turns, HALL);
        let me = turns.place(KITCHEN);
        assert_eq!(turns.stop_others(KITCHEN, me.id), 0);
        assert!(!hall.is_finished());
        hall.abort();
    }

    #[tokio::test]
    async fn it_does_not_stop_itself() {
        let turns = Arc::new(VoiceTurns::default());
        let (me, task) = thinking(&turns, KITCHEN);
        assert_eq!(turns.stop_others(KITCHEN, me), 0);
        assert!(!task.is_finished());
        task.abort();
    }

    #[tokio::test]
    async fn a_finished_turn_leaves_nothing_to_stop() {
        let turns = Arc::new(VoiceTurns::default());
        let place = turns.place(KITCHEN);
        let key = place.key();
        let task = tokio::spawn(async move {
            let _place = place;
        });
        let handle = task.abort_handle();
        task.await.unwrap();
        turns.started(key, handle);
        assert_eq!(turns.stop_others(KITCHEN, u64::MAX), 0);
    }
}
