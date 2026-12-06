//! A spoken turn handed to the assistant, answered when it is ready.
//!
//! Only what the fast model passes on, with `ask_the_assistant` or a
//! tool server's tool left to the assistant. A spoken rule and a podcast
//! are answered on the line instead (`keep_waiting`): a rule's answer
//! asks "shall I save it?" almost every time, and only a reply on the
//! line gets the microphone back for the answer.
//!
//! The assistant can take half a minute, and a satellite gives up after
//! ten silent seconds; "still thinking" every few seconds kept it on the
//! line, but the room heard nothing until the answer came. So the turn
//! ends at once with a short holding line, and the answer is said later
//! the way a notification is: on the room's open connection if a newer
//! turn has one, dialled otherwise.
//!
//! Dialled, never on the turn's own connection: the firmware plays one
//! stream per reply and hangs up at its audio-stop, so a second reply
//! there is lost. A dialled satellite plays what it is sent and never
//! opens its microphone afterwards, so a question in the answer waits
//! for the wake word like anything else.
//!
//! The work is on the satellite's list of turns, so "never mind" stops
//! it, and nothing is said later.

use super::{DispatchCtx, ask_assistant, assistant_on, keep_spoken_turn};
use crate::chat_loop::AUTOMATION_CHANGES;
use crate::prompt::SpeakerContext;
use crate::voice_turns::VoiceTurns;
use crate::{approvals, conversation, follow_up, profile};
use async_trait::async_trait;
use niles_core::RoomName;
use std::cell::Cell;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

/// The tool the fast model calls to give a spoken turn to the assistant.
/// It is never run: reaching for it is the hand-off.
pub(crate) const ASK_THE_ASSISTANT: &str = "ask_the_assistant";

/// Said when the assistant could not answer, rather than nothing.
pub(crate) const COULD_NOT: &str = "Sorry, I couldn't get to the bottom of that.";

/// The hand-off tool as the fast model sees it.
pub(crate) fn ask_the_assistant_tool() -> niles_llm::Tool {
    niles_llm::Tool {
        name: ASK_THE_ASSISTANT.into(),
        description: "Pass this request to the assistant, which answers a little later \
            through this satellite. It has tools you do not: mail, documents and artifacts, \
            browsing websites, the person's schedules, and research that takes several steps. \
            Call it only when the request needs one of those, or more work than a quick \
            answer. Never call it for a device, music, a timer, a scene, the weather, or \
            anything your own tools or knowledge answer."
            .into(),
        parameters: serde_json::json!({
            "type": "object",
            "properties": {},
        }),
    }
}

/// Says a text through a room's satellite after its turn has ended.
#[async_trait]
pub(crate) trait SayInRoom: Send + Sync {
    /// Whether it was said. `not_on` is the connection the turn's own
    /// reply went out on, which is closing.
    async fn say_in(&self, room: RoomName, text: &str, not_on: SocketAddr) -> bool;
}

#[async_trait]
impl SayInRoom for crate::wiring::notifications::WyomingDelivery {
    async fn say_in(&self, room: RoomName, text: &str, not_on: SocketAddr) -> bool {
        self.speak_in(room, text, Some(not_on)).await
    }
}

/// What the fast model reached for when it handed a turn on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Handed {
    /// An automation tool: a rule is being worked out.
    Rule,
    /// A tool server's tool the household left to the assistant.
    ToolServer,
    /// `ask_the_assistant`.
    Asked,
}

impl Handed {
    pub(crate) fn by(tool: &str) -> Self {
        if AUTOMATION_CHANGES.contains(&tool) {
            Self::Rule
        } else if tool == ASK_THE_ASSISTANT {
            Self::Asked
        } else {
            Self::ToolServer
        }
    }

    /// Whether the turn ends with a holding line and the answer comes
    /// later. Not for a rule, whose questions need the line kept open.
    pub(crate) fn answered_later(self) -> bool {
        !matches!(self, Self::Rule)
    }

    /// A question in the answer keeps a rule in talk: what is said next
    /// goes to the assistant too.
    fn heard(self, ctx: &DispatchCtx, reply: &str) {
        if follow_up::asks(reply)
            && let Some((_, proposals)) = ctx.automations.as_ref()
        {
            proposals.discussed();
        }
    }
}

const HOLDING: &[(&str, &str)] = &[
    ("Let me look into that properly", "One moment."),
    ("That needs a proper look", "I'll come back to you shortly."),
    ("Leave it with me", "I'll tell you when I have it."),
    ("I'll look into that", "Back in a moment."),
];

/// One of the holding lines, with their form of address when given.
pub(crate) fn holding_line(address: Option<&str>) -> String {
    let (first, second) = HOLDING[rand::random_range(0..HOLDING.len())];
    match address {
        Some(address) => format!("{first}, {address}. {second}"),
        None => format!("{first}. {second}"),
    }
}

tokio::task_local! {
    static HANDED: Cell<bool>;
}

/// Run a turn, and say whether it was handed on: its reply is then the
/// holding line, and the answer keeps itself when it comes.
pub(crate) async fn noting_hand_off<F: Future>(turn: F) -> (F::Output, bool) {
    HANDED
        .scope(Cell::new(false), async {
            let out = turn.await;
            (out, HANDED.with(Cell::get))
        })
        .await
}

fn note_handed() {
    let _ = HANDED.try_with(|h| h.set(true));
}

/// Run `work` after the turn, on `satellite`'s list of turns, then say
/// its answer, or [`COULD_NOT`], in `room`. `keep` gets an answer before
/// it is said.
pub(crate) fn answer_later<W, K>(
    turns: &Arc<VoiceTurns>,
    satellite: SocketAddr,
    room: RoomName,
    voice: Arc<dyn SayInRoom>,
    work: W,
    keep: K,
) -> tokio::task::JoinHandle<()>
where
    W: Future<Output = Option<String>> + Send + 'static,
    K: FnOnce(&str) + Send + 'static,
{
    let place = turns.place(satellite.ip());
    let key = place.key();
    let task = tokio::spawn(async move {
        let _place = place;
        let say = match work.await {
            Some(answer) => {
                keep(&answer);
                answer
            }
            None => COULD_NOT.to_string(),
        };
        if !voice.say_in(room.clone(), &say, satellite).await {
            tracing::warn!("[{satellite}] the assistant's answer could not be said in {room}");
        }
    });
    turns.started(key, task.abort_handle());
    task
}

/// Where a spoken turn's answer can be said later: the room of the
/// satellite that asked, with something to say it through.
fn later_in(
    ctx: &DispatchCtx,
    peer: SocketAddr,
    thread: &conversation::Thread,
) -> Option<(RoomName, Arc<dyn SayInRoom>)> {
    if !matches!(thread, conversation::Thread::Room(_)) || !assistant_on(ctx) {
        return None;
    }
    approvals::asker()
        .and_then(|a| a.satellite)
        .filter(|s| *s == peer)?;
    let room = ctx.satellites.room_for(peer)?.clone();
    Some((room, ctx.speak_later.clone()?))
}

/// Give a turn to the assistant. On a satellite, unless it is a rule, the
/// reply is a holding line and the answer comes later; otherwise it is
/// the answer, and `None` when the assistant could not give one.
pub(crate) async fn hand_over(
    ctx: &DispatchCtx,
    peer: SocketAddr,
    text: &str,
    thread: &conversation::Thread,
    speaker: &SpeakerContext,
    system_prompt: &str,
    handed: Handed,
) -> Option<String> {
    let later = handed
        .answered_later()
        .then(|| later_in(ctx, peer, thread))
        .flatten();
    let Some((room, voice)) = later else {
        let reply = ask_assistant(ctx, peer, text, thread, speaker, system_prompt, &[]).await?;
        handed.heard(ctx, &reply);
        return Some(reply);
    };
    let started = Instant::now();
    // The turn's scopes end with it; the assistant's tool calls still
    // belong to whoever asked.
    let asker = approvals::asker();
    let slug = profile::SPEAKER.try_with(Clone::clone).ok().flatten();
    let work = {
        let (ctx, text, thread) = (ctx.clone(), text.to_string(), thread.clone());
        let (speaker, prompt) = (speaker.clone(), system_prompt.to_string());
        async move {
            let ask = ask_assistant(&ctx, peer, &text, &thread, &speaker, &prompt, &[]);
            let ask = profile::SPEAKER.scope(slug, ask);
            match asker {
                Some(asker) => approvals::ASKER.scope(asker, ask).await,
                None => ask.await,
            }
        }
    };
    let keep = {
        let (ctx, text, speaker) = (ctx.clone(), text.to_string(), speaker.clone());
        move |answer: &str| {
            keep_spoken_turn(&ctx, peer, &text, answer, &speaker, started);
        }
    };
    tracing::info!("[{peer}] \"{text}\" goes to the assistant; the answer is said in {room}");
    answer_later(&ctx.voice_turns, peer, room, voice, work, keep);
    note_handed();
    Some(holding_line(address(ctx, speaker).as_deref()))
}

/// How to address the speaker in the holding line, rationed like a
/// confirmation's "Sir".
fn address(ctx: &DispatchCtx, speaker: &SpeakerContext) -> Option<String> {
    let SpeakerContext::Identified { name, known } = speaker else {
        return None;
    };
    let address = known.address.clone()?;
    ctx.courtesy
        .address_now(name, Instant::now())
        .then_some(address)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversation::{ConversationMemory, Thread};
    use std::sync::Mutex;
    use std::time::Duration;

    const KITCHEN_SATELLITE: &str = "10.0.0.7:50000";

    fn kitchen() -> RoomName {
        RoomName::parse("kitchen").unwrap()
    }

    fn satellite() -> SocketAddr {
        KITCHEN_SATELLITE.parse().unwrap()
    }

    /// Writes down what it is asked to say, and where.
    #[derive(Default)]
    struct Heard {
        said: Mutex<Vec<(String, String)>>,
    }

    #[async_trait]
    impl SayInRoom for Heard {
        async fn say_in(&self, room: RoomName, text: &str, _not_on: SocketAddr) -> bool {
            self.said
                .lock()
                .unwrap()
                .push((room.as_str().to_string(), text.to_string()));
            true
        }
    }

    impl Heard {
        fn said(&self) -> Vec<(String, String)> {
            self.said.lock().unwrap().clone()
        }
    }

    #[tokio::test]
    async fn the_answer_is_said_in_the_room_and_joins_its_conversation() {
        let turns = Arc::new(VoiceTurns::default());
        let heard = Arc::new(Heard::default());
        let memory = Arc::new(ConversationMemory::new(10, Duration::from_secs(600)));
        let thread = Thread::Room(Some(kitchen()));
        let keep = {
            let (memory, thread) = (memory.clone(), thread.clone());
            move |answer: &str| memory.record(&thread, "what's in my inbox?", answer)
        };
        answer_later(
            &turns,
            satellite(),
            kitchen(),
            heard.clone(),
            async { Some("Three new mails, one from the school.".to_string()) },
            keep,
        )
        .await
        .unwrap();
        assert_eq!(
            heard.said(),
            [(
                "kitchen".to_string(),
                "Three new mails, one from the school.".to_string()
            )]
        );
        let turns = memory.turns(&thread);
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].0, "what's in my inbox?");
        assert_eq!(turns[0].1, "Three new mails, one from the school.");
    }

    #[tokio::test]
    async fn a_failed_run_is_said_and_not_kept() {
        let turns = Arc::new(VoiceTurns::default());
        let heard = Arc::new(Heard::default());
        let kept = Arc::new(Mutex::new(false));
        let keep = {
            let kept = kept.clone();
            move |_: &str| *kept.lock().unwrap() = true
        };
        answer_later(
            &turns,
            satellite(),
            kitchen(),
            heard.clone(),
            async { None },
            keep,
        )
        .await
        .unwrap();
        assert_eq!(
            heard.said(),
            [("kitchen".to_string(), COULD_NOT.to_string())]
        );
        assert!(!*kept.lock().unwrap());
    }

    #[tokio::test]
    async fn never_mind_after_the_holding_line_means_nothing_is_said() {
        let turns = Arc::new(VoiceTurns::default());
        let heard = Arc::new(Heard::default());
        let (finish, finished) = tokio::sync::oneshot::channel::<()>();
        let task = answer_later(
            &turns,
            satellite(),
            kitchen(),
            heard.clone(),
            async move {
                let _ = finished.await;
                Some("Too late.".to_string())
            },
            |_: &str| {},
        );
        // "Niles, never mind", from the same satellite on a new connection.
        let never_mind = turns.place(satellite().ip());
        assert_eq!(turns.stop_others(satellite().ip(), never_mind.id), 1);
        let _ = finish.send(());
        assert!(task.await.unwrap_err().is_cancelled());
        assert!(heard.said().is_empty());
    }

    #[test]
    fn what_the_fast_model_asks_for_is_answered_later() {
        assert_eq!(Handed::by(ASK_THE_ASSISTANT), Handed::Asked);
        assert!(Handed::Asked.answered_later());
        assert_eq!(Handed::by("linear__create_issue"), Handed::ToolServer);
        assert!(Handed::ToolServer.answered_later());
    }

    #[test]
    fn a_rule_is_answered_on_the_line_so_its_question_is_listened_for() {
        for tool in AUTOMATION_CHANGES {
            assert_eq!(Handed::by(tool), Handed::Rule, "{tool}");
        }
        assert!(!Handed::Rule.answered_later());
    }

    #[test]
    fn the_holding_line_addresses_them_only_when_told_how() {
        for _ in 0..20 {
            let addressed = holding_line(Some("Sir"));
            assert!(addressed.contains(", Sir. "), "{addressed}");
            let plain = holding_line(None);
            assert!(!plain.contains(','), "{plain}");
            assert!(!follow_up::asks(&plain), "a holding line asks nothing");
        }
    }

    #[tokio::test]
    async fn a_turn_knows_when_it_was_handed_on() {
        let ((), handed) = noting_hand_off(async { note_handed() }).await;
        assert!(handed);
        let ((), handed) = noting_hand_off(async {}).await;
        assert!(!handed);
    }

    #[test]
    fn the_tool_says_what_stays_with_the_fast_model() {
        let tool = ask_the_assistant_tool();
        assert_eq!(tool.name, ASK_THE_ASSISTANT);
        for kept in ["device", "timer", "weather"] {
            assert!(tool.description.contains(kept), "{kept}");
        }
    }
}
