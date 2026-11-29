//! Answering Niles's question without the wake word.
//!
//! When a reply ends in a question, the satellite is told to listen once
//! more as soon as it has finished speaking, and the answer arrives
//! marked as one. The microphone opening without its name is exactly
//! what went wrong the day a television woke it fifty-three times, so an
//! answer is only taken when Niles really is waiting for one, from the
//! voice it asked, and only for a few rounds in a row.
//!
//! Niles also keeps, beside the question, the calls it asked about, so a
//! yes runs exactly them.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Host-side expiry for a stored question. The satellite itself stops
/// listening after six seconds of nobody talking; this longer expiry is a
/// conservative fallback when no answer event arrives to consume the question.
pub(crate) const WAITING: Duration = Duration::from_secs(60);

/// How long the satellite listens for an answer once a question has been
/// played: its six seconds of nobody talking, and a second for the answer's
/// first audio to arrive. An answer then holds the room as a turn of its own.
pub(crate) const ANSWER_WINDOW: Duration = Duration::from_secs(7);

/// Questions answered in a row before the wake word is needed again: a
/// conversation, not an open microphone.
pub(crate) const MAX_ROUNDS: u8 = 3;

/// A question asked through one satellite.
#[derive(Debug, Clone)]
pub(crate) struct Asked {
    /// Who was asked, when the voice was recognised.
    pub asker: Option<String>,
    /// What Niles knows of them: an answer too short to recognise — a
    /// "yes" — is theirs, and acts as theirs, calendar and notes alike.
    pub known: Option<crate::profile::Known>,
    /// Which question in a row this is, from 1.
    pub round: u8,
    at: Instant,
}

/// What to make of a session the satellite says is an answer.
#[derive(Debug, PartialEq)]
pub(crate) enum Verdict {
    /// Take it, as the answer to question `round`.
    Answer { round: u8 },
    /// No question is waiting: nothing Niles should act on.
    Unasked,
    /// Somebody else answered — or the television.
    OtherVoice,
}

/// The questions waiting for an answer, one per satellite.
///
/// Keyed by the satellite's address without the port: every wake is a
/// new connection from a new port, and the answer is one too.
#[derive(Default)]
pub(crate) struct FollowUps {
    waiting: Mutex<HashMap<IpAddr, Asked>>,
    held: Mutex<HashMap<IpAddr, Held>>,
}

/// One call held for a yes: the tool itself and the arguments the model
/// sent, without `how_sure`.
pub(crate) struct HeldCall {
    pub(crate) name: String,
    pub(crate) tool: Arc<dyn niles_tools::Tool>,
    pub(crate) args: serde_json::Value,
}

/// What Niles asked about at one satellite.
pub(crate) struct Held {
    /// The voice asked, when it was known: only it may answer.
    pub(crate) asker: Option<String>,
    pub(crate) calls: Vec<HeldCall>,
    at: Instant,
}

impl FollowUps {
    /// Wait for an answer at `peer`, from `asker` if the voice was known.
    pub(crate) fn expect(
        &self,
        peer: SocketAddr,
        asker: Option<String>,
        known: Option<crate::profile::Known>,
        round: u8,
    ) {
        self.lock().insert(
            peer.ip(),
            Asked {
                asker,
                known,
                round,
                at: Instant::now(),
            },
        );
    }

    /// The question waiting at `peer`, if there is one still worth
    /// answering. Taken: one question, one answer.
    pub(crate) fn take(&self, peer: SocketAddr) -> Option<Asked> {
        self.take_at(peer, Instant::now())
    }

    fn take_at(&self, peer: SocketAddr, now: Instant) -> Option<Asked> {
        self.lock()
            .remove(&peer.ip())
            .filter(|asked| now.duration_since(asked.at) <= WAITING)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<IpAddr, Asked>> {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Keep `call` waiting for a yes at `peer`. The calls held in one
    /// turn add up; another voice's newer question replaces an older one,
    /// because the satellite listens for the newest.
    pub(crate) fn hold(&self, peer: SocketAddr, asker: Option<String>, call: HeldCall) {
        let now = Instant::now();
        let mut all = self.lock_held();
        let fresh = match all.get(&peer.ip()) {
            Some(h) => h.asker != asker || now.duration_since(h.at) > WAITING,
            None => true,
        };
        if fresh {
            all.insert(
                peer.ip(),
                Held {
                    asker,
                    calls: Vec::new(),
                    at: now,
                },
            );
        }
        let entry = all
            .get_mut(&peer.ip())
            .expect("inserted above when missing");
        if !entry
            .calls
            .iter()
            .any(|c| c.name == call.name && c.args == call.args)
        {
            entry.calls.push(call);
        }
        entry.at = now;
    }

    /// Whether anything is held at `peer` from `since` on: this turn's,
    /// not a question left over from an earlier one.
    pub(crate) fn held_since(&self, peer: SocketAddr, since: Instant) -> bool {
        self.lock_held()
            .get(&peer.ip())
            .is_some_and(|h| h.at >= since)
    }

    /// The calls waiting for a yes at `peer`, for `answering` to run.
    /// Taken: one question, one answer. Another voice's, or a voice that
    /// wasn't recognised when the asker was known, leaves them waiting.
    pub(crate) fn take_held(&self, peer: SocketAddr, answering: Option<&str>) -> Option<Held> {
        self.take_held_at(peer, answering, Instant::now())
    }

    fn take_held_at(
        &self,
        peer: SocketAddr,
        answering: Option<&str>,
        now: Instant,
    ) -> Option<Held> {
        let mut all = self.lock_held();
        let held = all.get(&peer.ip())?;
        let lapsed = now.duration_since(held.at) > WAITING;
        let other_voice = held.asker.as_deref().is_some_and(|a| answering != Some(a));
        if lapsed {
            all.remove(&peer.ip());
            return None;
        }
        if other_voice {
            return None;
        }
        all.remove(&peer.ip())
    }

    /// Forget what is held at `peer` from `since` on: the turn went to
    /// the assistant, which starts it again.
    pub(crate) fn drop_held_since(&self, peer: SocketAddr, since: Instant) {
        let mut all = self.lock_held();
        if all.get(&peer.ip()).is_some_and(|h| h.at >= since) {
            all.remove(&peer.ip());
        }
    }

    fn lock_held(&self) -> std::sync::MutexGuard<'_, HashMap<IpAddr, Held>> {
        self.held.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Whether an answer is the one Niles is waiting for.
///
/// `speaker` is who the answer sounds like, and `recognising` whether
/// voices are being recognised at all. With recognition on, an answer
/// in somebody else's voice is not taken; a question asked of somebody
/// Niles did not know is not opened to the room in the first place.
///
/// A voice nobody is recognised in is taken. Over music it is the usual
/// case, not the odd one: Mark asked, then answered with Gavin DeGraw
/// playing, scored 0.29 against his own voice, and the answer he gave
/// was thrown away as somebody else's. The window is seconds long and
/// opens only after a question, which is all the guard the television
/// needs.
pub(crate) fn judge(asked: Option<Asked>, speaker: Option<&str>, recognising: bool) -> Verdict {
    let Some(asked) = asked else {
        return Verdict::Unasked;
    };
    if recognising
        && let Some(speaker) = speaker
        && asked.asker.as_deref() != Some(speaker)
    {
        return Verdict::OtherVoice;
    }
    Verdict::Answer { round: asked.round }
}

/// Whether a reply is a question worth listening for an answer to.
///
/// Not "Sorry?": that is said to whatever was not understood, which is
/// as often the television as a person, and listening after it would
/// let the television carry on a conversation with itself.
pub(crate) fn asks(reply: &str) -> bool {
    let reply = reply.trim_end();
    reply.ends_with('?') && reply != crate::response::didnt_catch_that()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer() -> SocketAddr {
        "192.168.69.188:51833".parse().unwrap()
    }

    fn asked(asker: Option<&str>) -> Option<Asked> {
        Some(Asked {
            asker: asker.map(String::from),
            known: None,
            round: 1,
            at: Instant::now(),
        })
    }

    #[test]
    fn a_question_is_asked_and_a_statement_is_not() {
        assert!(asks("Shall I put some of them out?"));
        assert!(asks("Which room, Sir?  "));
        assert!(!asks("Done."));
        assert!(!asks("Sorry, I didn't recognise your voice."));
    }

    #[test]
    fn sorry_is_not_a_question_to_wait_on() {
        assert!(!asks(&crate::response::didnt_catch_that()));
    }

    #[test]
    fn the_voice_that_was_asked_may_answer() {
        assert_eq!(
            judge(asked(Some("Mark")), Some("Mark"), true),
            Verdict::Answer { round: 1 }
        );
    }

    #[test]
    fn another_voice_may_not() {
        assert_eq!(
            judge(asked(Some("Mark")), Some("Majse"), true),
            Verdict::OtherVoice
        );
    }

    #[test]
    fn a_voice_drowned_by_music_may() {
        // Nobody recognised: over music, that is the person who was asked.
        assert_eq!(
            judge(asked(Some("Mark")), None, true),
            Verdict::Answer { round: 1 }
        );
    }

    #[test]
    fn without_recognition_the_answer_is_taken() {
        assert_eq!(
            judge(asked(None), None, false),
            Verdict::Answer { round: 1 }
        );
    }

    #[test]
    fn an_answer_nobody_asked_for_is_not_acted_on() {
        assert_eq!(judge(None, Some("Mark"), true), Verdict::Unasked);
    }

    #[test]
    fn a_question_is_answered_once() {
        let waiting = FollowUps::default();
        waiting.expect(peer(), Some("Mark".into()), None, 1);
        assert!(waiting.take(peer()).is_some());
        assert!(waiting.take(peer()).is_none());
    }

    #[test]
    fn a_question_left_too_long_lapses() {
        let waiting = FollowUps::default();
        waiting.expect(peer(), None, None, 1);
        let later = Instant::now() + WAITING + Duration::from_secs(1);
        assert!(waiting.take_at(peer(), later).is_none());
    }

    #[test]
    fn the_answer_comes_from_a_new_connection() {
        let waiting = FollowUps::default();
        waiting.expect(peer(), None, None, 1);
        let next: SocketAddr = "192.168.69.188:51834".parse().unwrap();
        assert!(waiting.take(next).is_some());
    }

    #[test]
    fn each_satellite_waits_for_its_own_answer() {
        let waiting = FollowUps::default();
        waiting.expect(peer(), None, None, 1);
        let other: SocketAddr = "192.168.69.189:40000".parse().unwrap();
        assert!(waiting.take(other).is_none());
        assert!(waiting.take(peer()).is_some());
    }

    struct Echo;

    #[async_trait::async_trait]
    impl niles_tools::Tool for Echo {
        fn descriptor(&self) -> niles_tools::ToolDescriptor {
            niles_tools::ToolDescriptor {
                name: "echo".into(),
                description: "echo".into(),
                parameters: serde_json::json!({}),
            }
        }

        async fn execute(&self, args: serde_json::Value) -> niles_tools::Result<serde_json::Value> {
            Ok(args)
        }
    }

    fn held_call(name: &str, args: serde_json::Value) -> HeldCall {
        HeldCall {
            name: name.into(),
            tool: Arc::new(Echo),
            args,
        }
    }

    #[test]
    fn a_held_call_is_answered_once() {
        let follow_ups = FollowUps::default();
        follow_ups.hold(
            peer(),
            None,
            held_call("set_timer", serde_json::json!({"duration_seconds": 600})),
        );
        assert!(follow_ups.take_held(peer(), None).is_some());
        assert!(follow_ups.take_held(peer(), None).is_none());
    }

    #[test]
    fn a_held_call_lapses_with_the_question() {
        let follow_ups = FollowUps::default();
        follow_ups.hold(peer(), None, held_call("set_timer", serde_json::json!({})));
        let later = Instant::now() + WAITING + Duration::from_secs(1);
        assert!(follow_ups.take_held_at(peer(), None, later).is_none());
    }

    #[test]
    fn only_the_voice_asked_may_answer() {
        let follow_ups = FollowUps::default();
        follow_ups.hold(
            peer(),
            Some("mark".into()),
            held_call("set_timer", serde_json::json!({})),
        );
        assert!(follow_ups.take_held(peer(), Some("majse")).is_none());
        assert!(follow_ups.take_held(peer(), None).is_none());
        assert!(follow_ups.held_since(peer(), Instant::now() - Duration::from_secs(1)));
        assert!(follow_ups.take_held(peer(), Some("mark")).is_some());
    }

    #[test]
    fn an_unknown_asker_is_answered_by_anybody() {
        let follow_ups = FollowUps::default();
        follow_ups.hold(peer(), None, held_call("set_timer", serde_json::json!({})));
        assert!(follow_ups.take_held(peer(), Some("anybody")).is_some());
    }

    #[test]
    fn calls_held_in_one_turn_add_up_and_a_repeat_is_held_once() {
        let follow_ups = FollowUps::default();
        follow_ups.hold(
            peer(),
            None,
            held_call("set_timer", serde_json::json!({"duration_seconds": 600})),
        );
        follow_ups.hold(
            peer(),
            None,
            held_call("set_device", serde_json::json!({"on": true})),
        );
        follow_ups.hold(
            peer(),
            None,
            held_call("set_timer", serde_json::json!({"duration_seconds": 600})),
        );
        let held = follow_ups.take_held(peer(), None).expect("held");
        assert_eq!(held.calls.len(), 2);
    }

    #[test]
    fn another_voices_hold_replaces_the_older_one() {
        let follow_ups = FollowUps::default();
        follow_ups.hold(
            peer(),
            Some("mark".into()),
            held_call("set_timer", serde_json::json!({})),
        );
        follow_ups.hold(
            peer(),
            Some("majse".into()),
            held_call("set_device", serde_json::json!({})),
        );
        assert!(follow_ups.take_held(peer(), Some("mark")).is_none());
        let held = follow_ups.take_held(peer(), Some("majse")).expect("held");
        assert_eq!(held.calls.len(), 1);
        assert_eq!(held.calls[0].name, "set_device");
    }

    #[test]
    fn each_satellite_holds_its_own() {
        let follow_ups = FollowUps::default();
        follow_ups.hold(peer(), None, held_call("set_timer", serde_json::json!({})));
        let other: SocketAddr = "192.168.69.189:40000".parse().unwrap();
        assert!(follow_ups.take_held(other, None).is_none());
        assert!(follow_ups.take_held(peer(), None).is_some());
    }

    #[test]
    fn held_since_and_drop_held_since_see_only_this_turn() {
        let follow_ups = FollowUps::default();
        let before = Instant::now() - Duration::from_secs(1);
        follow_ups.hold(peer(), None, held_call("set_timer", serde_json::json!({})));
        let after = Instant::now() + Duration::from_secs(1);
        assert!(follow_ups.held_since(peer(), before));
        assert!(!follow_ups.held_since(peer(), after));
        follow_ups.drop_held_since(peer(), after);
        assert!(follow_ups.held_since(peer(), before));
        follow_ups.drop_held_since(peer(), before);
        assert!(!follow_ups.held_since(peer(), before));
    }
}
