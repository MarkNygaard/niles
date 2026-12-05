//! How sure the fast model is of an action on a spoken turn. Sure, and
//! it runs. Anything less, or anything hard to undo, and Niles holds the
//! call at the satellite and asks; a yes runs exactly what was held
//! (`follow_up.rs`). Typed turns are not gated: typed words are not
//! misheard.

use crate::approvals;
use crate::dispatch::DispatchCtx;
use crate::follow_up::{FollowUps, Held, HeldCall};
use crate::prompt::SpeakerContext;
use crate::response::{self, Ran};
use niles_llm::ToolCall;
use niles_scheduler::TimerStore;
use niles_tools::{Effect, ToolRegistry};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::time::Instant;

/// Why not `confidence`: no tool's own argument is called that, so it
/// can be added to any tool and taken off again.
pub(crate) const HOW_SURE: &str = "how_sure";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Confidence {
    Sure,
    Probably,
    Guessing,
}

impl Confidence {
    fn parse(word: &str) -> Option<Self> {
        match word.trim().to_lowercase().as_str() {
            "sure" => Some(Self::Sure),
            "probably" => Some(Self::Probably),
            "guessing" => Some(Self::Guessing),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Sure => "sure",
            Self::Probably => "probably",
            Self::Guessing => "guessing",
        }
    }
}

fn how_sure_schema() -> Value {
    // Kept short on purpose: the tool list is the expensive part of the
    // prompt.
    json!({
        "type": "string",
        "enum": ["sure", "probably", "guessing"],
        "description": "How sure you are that this is what the person asked for."
    })
}

/// Add `how_sure` to a tool's schema. A schema that is not an object, or
/// whose `properties` or `required` are the wrong shape, is left alone:
/// every real schema is an object (plugins check `"type":"object"` and
/// MCP requires it).
fn add_how_sure(schema: &mut Value) {
    let Some(object) = schema.as_object_mut() else {
        return;
    };
    let properties = object.entry("properties").or_insert_with(|| json!({}));
    let Some(properties) = properties.as_object_mut() else {
        return;
    };
    properties.insert(HOW_SURE.to_string(), how_sure_schema());
    let required = object.entry("required").or_insert_with(|| json!([]));
    let Some(required) = required.as_array_mut() else {
        return;
    };
    if !required.iter().any(|r| r == HOW_SURE) {
        required.push(json!(HOW_SURE));
    }
}

/// Take `how_sure` off the arguments before any tool sees them, and say
/// what it was. Missing, not a string, or an unknown word is `None`.
fn take_how_sure(args: &mut Value) -> Option<Confidence> {
    let word = args.as_object_mut()?.remove(HOW_SURE)?;
    Confidence::parse(word.as_str()?)
}

/// Appended to the fast model's system message on spoken turns, and only
/// there: the assistant is never given the field.
pub(crate) const PROMPT: &str = "\
\n\n# Acting on what you heard\n\nEvery tool that changes something takes how_sure: how sure you \
are that this is what the person asked for.\n\n- sure: they asked for it plainly. Niles does it; \
then say plainly what was done (\"Timer set for ten minutes.\").\n- probably: you filled in \
something they left out, or a word you may have misheard.\n- guessing: you are working out what \
they might want.\n\nOn probably or guessing, and for a lock or an alarm however sure you are, \
Niles holds the call instead of running it. Then end your turn with one short question, ending \
with a question mark, about exactly that call (\"Did you want a ten-minute timer?\"). Niles hears \
the yes or no itself; never call it again yourself.\n\nWords after a complete request are often \
somebody else in the room. \"Set a timer for ten minutes. Niles, yeah, start the setting\" asks \
for a ten-minute timer, and you are sure of it.\n";

/// What the model reads in place of a held call's result, when the call
/// is only unsure.
const UNSURE: &str = "Nothing has happened yet: Niles holds this until the person says yes. End \
    your turn with one short question, ending with a question mark, about exactly this (\"Did you \
    want a ten-minute timer?\"). Niles hears their yes or no itself. Do not say it is done, and \
    do not call it again.";

/// What the model reads in place of a held call's result, when the call
/// is hard to undo.
const HARD: &str = "Nothing has happened yet: this is hard to undo, so Niles always asks first. \
    End your turn with one short question, ending with a question mark, about exactly this \
    (\"Shall I unlock the front door?\"). Niles hears their yes or no itself. Do not say it is \
    done, and do not call it again.";

fn held_note(effect: Effect) -> Value {
    let note = if effect == Effect::HardToUndo {
        HARD
    } else {
        UNSURE
    };
    json!({"done": false, "waiting_for_yes": true, "note": note})
}

/// Whether this turn asked about anything before the model's latest
/// response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Before {
    NothingHeld,
    SomethingHeld,
}

#[must_use]
pub(crate) enum Gate {
    /// Run it: the call, with `how_sure` taken off.
    Run(ToolCall),
    /// Held for a yes: the note the model reads in place of a result.
    Held(Value),
}

/// A spoken turn's gate: offers `how_sure` on the acting tools, holds
/// the calls the model is not sure of, and sees that a turn that held
/// something ends in a question.
pub(crate) struct Asking<'a> {
    follow_ups: &'a FollowUps,
    satellite: SocketAddr,
    asker: Option<String>,
    started: Instant,
}

impl<'a> Asking<'a> {
    /// Tests build the gate directly; a turn gets its own from
    /// [`Self::for_turn`].
    #[cfg(test)]
    pub(crate) fn new(
        follow_ups: &'a FollowUps,
        satellite: SocketAddr,
        asker: Option<String>,
        started: Instant,
    ) -> Self {
        Self {
            follow_ups,
            satellite,
            asker,
            started,
        }
    }

    /// The gate for this turn, when it is spoken: typed, CLI and
    /// background turns get none.
    pub(crate) fn for_turn(follow_ups: &'a FollowUps, started: Instant) -> Option<Self> {
        let asker = crate::approvals::asker()?;
        let satellite = asker.satellite?;
        Some(Self {
            follow_ups,
            satellite,
            asker: asker.slug,
            started,
        })
    }

    /// Add `how_sure` to the schema of every tool that acts.
    pub(crate) fn offer(&self, tools: &mut [niles_llm::Tool], registry: &ToolRegistry) {
        for tool in tools.iter_mut() {
            match registry.tool(&tool.name).map(|t| t.effect()) {
                Some(Effect::Reads | Effect::AsksFirst) | None => {}
                // Every other effect, including ones added later, acts.
                Some(_) => add_how_sure(&mut tool.parameters),
            }
        }
    }

    /// Whether this turn has already held something.
    pub(crate) fn before(&self) -> Before {
        if self.follow_ups.held_since(self.satellite, self.started) {
            Before::SomethingHeld
        } else {
            Before::NothingHeld
        }
    }

    /// Run or hold one call. `how_sure` comes off either way, so no tool
    /// ever sees it.
    pub(crate) fn gate(&self, call: &ToolCall, registry: &ToolRegistry, before: Before) -> Gate {
        let mut args = call.arguments.clone();
        let how_sure = take_how_sure(&mut args);
        let stripped = ToolCall {
            id: call.id.clone(),
            name: call.name.clone(),
            arguments: args.clone(),
        };
        let Some(tool) = registry.tool(&call.name) else {
            // Gone between listing and calling: `execute` reports it.
            return Gate::Run(stripped);
        };
        let effect = tool.effect();
        let label = how_sure.map(|c| c.label()).unwrap_or("missing");
        match effect {
            Effect::Reads | Effect::AsksFirst => Gate::Run(stripped),
            Effect::Acts if how_sure == Some(Confidence::Sure) && before == Before::NothingHeld => {
                tracing::info!(
                    "[{}] {}: how_sure={label} -> ran",
                    self.satellite,
                    call.name
                );
                Gate::Run(stripped)
            }
            _ => {
                if matches!(effect, Effect::Acts | Effect::HardToUndo) {
                    tracing::info!(
                        "[{}] {}: how_sure={label} -> held for a yes",
                        self.satellite,
                        call.name
                    );
                }
                self.follow_ups.hold(
                    self.satellite,
                    self.asker.clone(),
                    HeldCall {
                        name: call.name.clone(),
                        tool,
                        args,
                    },
                );
                Gate::Held(held_note(effect))
            }
        }
    }

    /// The turn went to the assistant, which starts it again: nothing the
    /// fast model held may run on a later yes.
    pub(crate) fn let_go(&self) {
        self.follow_ups
            .drop_held_since(self.satellite, self.started);
    }

    /// Whatever answered, a turn that held a call for a yes asks about it.
    #[must_use]
    pub(crate) fn asked(&self, reply: Option<String>) -> Option<String> {
        if !self.follow_ups.held_since(self.satellite, self.started) {
            return reply;
        }
        if reply.as_deref().is_some_and(crate::follow_up::asks) {
            return reply;
        }
        tracing::info!(
            "[{}] a call waits for a yes and the reply did not ask; asking instead",
            self.satellite
        );
        Some(response::held_not_asked())
    }
}

/// A yes or no to what Niles held at this satellite: decided here, from
/// the words, never by the model. Anything else lets it go.
pub(crate) async fn answer_to_held(
    ctx: &DispatchCtx,
    peer: SocketAddr,
    text: &str,
    speaker: &SpeakerContext,
) -> Option<String> {
    // Typed words have no satellite, and nothing is held for them; every
    // app turn shares APP_PEER.
    crate::approvals::asker().and_then(|a| a.satellite)?;
    let answering = match speaker {
        SpeakerContext::Identified { known, .. } => known.slug.as_deref(),
        _ => None,
    };
    answered(&ctx.follow_ups, &ctx.timers, peer, text, answering).await
}

/// The held half of [`answer_to_held`], with the stores passed in so the
/// chat loop's tests drive it without a `DispatchCtx`.
pub(crate) async fn answered(
    follow_ups: &FollowUps,
    timers: &TimerStore,
    peer: SocketAddr,
    text: &str,
    answering: Option<&str>,
) -> Option<String> {
    let held = follow_ups.take_held(peer, answering)?;
    if crate::dispatch::hearing::is_stopping_an_alarm(text, timers) {
        // "Stop" to a ringing timer is about the timer.
        tracing::info!("[{peer}] let go of what waited for a yes: stopping an alarm");
        return None;
    }
    match niles_tools::automations::answer(text) {
        Some(true) => Some(run_held(peer, held).await),
        Some(false) => {
            tracing::info!("[{peer}] declined by voice");
            Some(response::held_declined())
        }
        None => {
            tracing::info!(
                "[{peer}] let go of what waited for a yes: the answer was not a yes or a no"
            );
            None
        }
    }
}

/// Run what was held, in order, and say how it went. It runs within the
/// yes turn's own `ASKER` and `SPEAKER` scope, which the voice check
/// makes the same person's.
async fn run_held(peer: SocketAddr, held: Held) -> String {
    let total = held.calls.len();
    let mut ran = 0;
    let mut first_reason: Option<String> = None;
    for call in &held.calls {
        let outcome: Result<(), Option<String>> = match call.tool.execute(call.args.clone()).await {
            Ok(v) => match v.get("error").and_then(Value::as_str) {
                // The music and TV tools fail with an "error" string.
                Some(error) => Err(Some(error.to_string())),
                None => Ok(()),
            },
            Err(e) => {
                // Only words written for a person are spoken; the rest is
                // for the log.
                let reason = match &e {
                    niles_tools::Error::Plugin(s)
                    | niles_tools::Error::Remote(s)
                    | niles_tools::Error::Lapsed(s) => Some(s.clone()),
                    _ => {
                        tracing::warn!("[{peer}] {} failed on a spoken yes: {e}", call.name);
                        None
                    }
                };
                Err(reason)
            }
        };
        match outcome {
            Ok(()) => {
                ran += 1;
                tracing::info!("[{peer}] {} ran on a spoken yes", call.name);
            }
            Err(why) => {
                if first_reason.is_none() {
                    first_reason = why;
                }
            }
        }
    }
    if ran == total {
        return response::held_done();
    }
    let part = if ran == 0 { Ran::Nothing } else { Ran::Part };
    response::held_failed(part, first_reason.as_deref())
}

/// The assistant is not asked how sure it is, but a lock is never opened
/// on its word: a hard-to-undo call over MCP on a spoken turn is held
/// for a yes, as the fast model's would be.
pub(crate) fn hold_hard_to_undo(
    tools: &ToolRegistry,
    follow_ups: &FollowUps,
    asker: Option<&approvals::Asker>,
    message: &Value,
) -> Option<Value> {
    let asker = asker?;
    let satellite = asker.satellite?;
    if message["method"] != "tools/call" {
        return None;
    }
    let params = &message["params"];
    let name = params["name"].as_str()?;
    let tool = tools.tool(name)?;
    if tool.effect() != Effect::HardToUndo {
        return None;
    }
    let mut args = params["arguments"].clone();
    if args.is_null() {
        args = json!({});
    }
    take_how_sure(&mut args);
    follow_ups.hold(
        satellite,
        asker.slug.clone(),
        HeldCall {
            name: name.to_string(),
            tool,
            args,
        },
    );
    tracing::info!("[{satellite}] {name}: hard to undo; the assistant's call is held for a yes");
    Some(json!({
        "jsonrpc": "2.0",
        "id": message["id"].clone(),
        "result": {
            "content": [{ "type": "text", "text": held_note(Effect::HardToUndo).to_string() }],
            "isError": false
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use parking_lot::Mutex;
    use std::sync::Arc;

    fn peer() -> SocketAddr {
        "192.168.69.188:51833".parse().unwrap()
    }

    struct Stub {
        name: &'static str,
        effect: Effect,
        parameters: Value,
        result: Value,
        ran: Arc<Mutex<Vec<Value>>>,
    }

    impl Stub {
        fn new(name: &'static str, effect: Effect) -> (Self, Arc<Mutex<Vec<Value>>>) {
            let ran = Arc::new(Mutex::new(Vec::new()));
            (
                Self {
                    name,
                    effect,
                    parameters: json!({"type":"object","properties":{},"required":[]}),
                    result: json!({"ok": true}),
                    ran: ran.clone(),
                },
                ran,
            )
        }
    }

    #[async_trait::async_trait]
    impl niles_tools::Tool for Stub {
        fn descriptor(&self) -> niles_tools::ToolDescriptor {
            niles_tools::ToolDescriptor {
                name: self.name.into(),
                description: "stub".into(),
                parameters: self.parameters.clone(),
            }
        }

        async fn execute(&self, args: Value) -> niles_tools::Result<Value> {
            self.ran.lock().push(args);
            Ok(self.result.clone())
        }

        fn effect(&self) -> Effect {
            self.effect
        }
    }

    fn registry_with(stubs: Vec<Stub>) -> ToolRegistry {
        let mut registry = ToolRegistry::new();
        for stub in stubs {
            registry.register(Box::new(stub));
        }
        registry
    }

    fn call(name: &str, args: Value) -> ToolCall {
        ToolCall {
            id: "c1".into(),
            name: name.into(),
            arguments: args,
        }
    }

    fn asking(follow_ups: &FollowUps) -> Asking<'_> {
        Asking::new(follow_ups, peer(), Some("mark".into()), Instant::now())
    }

    #[test]
    fn how_sure_is_added_to_tools_that_act_and_not_to_reads_or_cards() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let registry = registry_with(vec![
            Stub::new("acts", Effect::Acts).0,
            Stub::new("reads", Effect::Reads).0,
            Stub::new("card", Effect::AsksFirst).0,
        ]);
        let mut tools = registry.llm_tools();
        asking.offer(&mut tools, &registry);
        let acts = tools.iter().find(|t| t.name == "acts").unwrap();
        assert_eq!(
            acts.parameters["properties"]["how_sure"]["enum"],
            json!(["sure", "probably", "guessing"])
        );
        assert!(
            acts.parameters["required"]
                .as_array()
                .unwrap()
                .contains(&json!("how_sure"))
        );
        let plain = json!({"type":"object","properties":{},"required":[]});
        assert_eq!(
            tools.iter().find(|t| t.name == "reads").unwrap().parameters,
            plain
        );
        assert_eq!(
            tools.iter().find(|t| t.name == "card").unwrap().parameters,
            plain
        );
    }

    #[test]
    fn how_sure_is_added_to_a_schema_with_no_properties_or_required() {
        let mut schema = json!({"type": "object"});
        add_how_sure(&mut schema);
        assert_eq!(
            schema["properties"]["how_sure"]["enum"],
            json!(["sure", "probably", "guessing"])
        );
        assert_eq!(schema["required"], json!(["how_sure"]));
    }

    #[test]
    fn how_sure_is_taken_off_before_a_tool_runs() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let registry = registry_with(vec![Stub::new("acts", Effect::Acts).0]);
        for word in ["sure", " Sure ", "SURE"] {
            let Gate::Run(stripped) = asking.gate(
                &call("acts", json!({"x": 1, "how_sure": word})),
                &registry,
                Before::NothingHeld,
            ) else {
                panic!("{word} should run");
            };
            assert_eq!(stripped.arguments, json!({"x": 1}));
        }
    }

    #[test]
    fn sure_runs_and_anything_less_is_held() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let registry = registry_with(vec![Stub::new("acts", Effect::Acts).0]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"how_sure": "sure"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Run(_)
        ));
        for args in [
            json!({"x": 1, "how_sure": "probably"}),
            json!({"x": 1, "how_sure": "guessing"}),
            json!({"x": 1}),
            json!({"x": 1, "how_sure": "certain"}),
        ] {
            let gate = asking.gate(&call("acts", args.clone()), &registry, Before::NothingHeld);
            assert!(matches!(gate, Gate::Held(_)), "{args} should be held");
        }
        let held = follow_ups.take_held(peer(), Some("mark")).expect("held");
        // The same call, however unsure, is held once.
        assert_eq!(held.calls.len(), 1);
        assert_eq!(
            held.calls[0].args,
            json!({"x": 1}),
            "stripped before holding"
        );
    }

    #[test]
    fn a_lock_is_held_however_sure() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let registry = registry_with(vec![Stub::new("lock", Effect::HardToUndo).0]);
        assert!(matches!(
            asking.gate(
                &call("lock", json!({"how_sure": "sure"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
    }

    #[test]
    fn reads_and_cards_run_as_called() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let registry = registry_with(vec![
            Stub::new("acts", Effect::Acts).0,
            Stub::new("reads", Effect::Reads).0,
            Stub::new("card", Effect::AsksFirst).0,
        ]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"how_sure": "guessing"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
        let before = asking.before();
        assert_eq!(before, Before::SomethingHeld);
        assert!(matches!(
            asking.gate(&call("reads", json!({})), &registry, before),
            Gate::Run(_)
        ));
        assert!(matches!(
            asking.gate(&call("card", json!({})), &registry, before),
            Gate::Run(_)
        ));
    }

    #[test]
    fn once_something_waits_nothing_else_runs_on_the_models_word() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let registry = registry_with(vec![Stub::new("acts", Effect::Acts).0]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"how_sure": "sure"})),
                &registry,
                Before::SomethingHeld
            ),
            Gate::Held(_)
        ));
    }

    #[test]
    fn a_turn_that_held_something_ends_in_a_question() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        assert_eq!(
            asking.asked(Some("Timer set.".into())),
            Some("Timer set.".into())
        );
        let registry = registry_with(vec![Stub::new("acts", Effect::Acts).0]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"how_sure": "guessing"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
        assert_eq!(
            asking.asked(Some("Timer set.".into())),
            Some(response::held_not_asked())
        );
        assert_eq!(
            asking.asked(Some("Did you want a ten-minute timer?".into())),
            Some("Did you want a ten-minute timer?".into())
        );
        assert_eq!(asking.asked(None), Some(response::held_not_asked()));
    }

    fn timers() -> TimerStore {
        TimerStore::new()
    }

    #[tokio::test]
    async fn yes_runs_exactly_what_was_held() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let (stub, ran) = Stub::new("acts", Effect::Acts);
        let registry = registry_with(vec![stub]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"x": 1, "how_sure": "guessing"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
        let timers = timers();
        let reply = answered(&follow_ups, &timers, peer(), "yes please", Some("mark")).await;
        assert_eq!(reply, Some("Done.".into()));
        assert_eq!(*ran.lock(), vec![json!({"x": 1})]);
    }

    #[tokio::test]
    async fn a_batch_that_partly_runs_says_so() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let (good, ran) = Stub::new("good", Effect::Acts);
        let (mut bad, _bad_ran) = Stub::new("bad", Effect::Acts);
        bad.result = json!({"error": "The TV is off."});
        let registry = registry_with(vec![good, bad]);
        for name in ["good", "bad"] {
            assert!(matches!(
                asking.gate(
                    &call(name, json!({"how_sure": "guessing"})),
                    &registry,
                    Before::NothingHeld
                ),
                Gate::Held(_)
            ));
        }
        let timers = timers();
        let reply = answered(&follow_ups, &timers, peer(), "yes", Some("mark")).await;
        assert_eq!(
            reply,
            Some("I could only do part of that. The TV is off.".into())
        );
        assert_eq!(*ran.lock(), vec![json!({})], "the one that could, ran");
    }

    #[tokio::test]
    async fn no_drops_it() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let (stub, ran) = Stub::new("acts", Effect::Acts);
        let registry = registry_with(vec![stub]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"how_sure": "guessing"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
        let timers = timers();
        let reply = answered(&follow_ups, &timers, peer(), "no", Some("mark")).await;
        assert_eq!(reply, Some("All right, I won't.".into()));
        assert!(ran.lock().is_empty());
        assert!(!follow_ups.held_since(peer(), Instant::now() - std::time::Duration::from_secs(1)));
    }

    #[tokio::test]
    async fn anything_else_lets_it_go() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let (stub, ran) = Stub::new("acts", Effect::Acts);
        let registry = registry_with(vec![stub]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"how_sure": "guessing"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
        let timers = timers();
        let reply = answered(
            &follow_ups,
            &timers,
            peer(),
            "make it fifteen",
            Some("mark"),
        )
        .await;
        assert_eq!(reply, None);
        assert!(ran.lock().is_empty());
        assert!(!follow_ups.held_since(peer(), Instant::now() - std::time::Duration::from_secs(1)));
    }

    #[tokio::test]
    async fn another_voice_cannot_answer() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let (stub, ran) = Stub::new("acts", Effect::Acts);
        let registry = registry_with(vec![stub]);
        assert!(matches!(
            asking.gate(
                &call("acts", json!({"how_sure": "guessing"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
        let timers = timers();
        let reply = answered(&follow_ups, &timers, peer(), "yes", Some("majse")).await;
        assert_eq!(reply, None);
        assert!(ran.lock().is_empty());
        assert!(follow_ups.held_since(peer(), Instant::now() - std::time::Duration::from_secs(1)));
    }

    #[tokio::test]
    async fn a_failed_call_says_it_couldnt() {
        let follow_ups = FollowUps::default();
        let asking = asking(&follow_ups);
        let (mut stub, _ran) = Stub::new("tv", Effect::Acts);
        stub.result = json!({"error": "The TV is off."});
        let registry = registry_with(vec![stub]);
        assert!(matches!(
            asking.gate(
                &call("tv", json!({"how_sure": "guessing"})),
                &registry,
                Before::NothingHeld
            ),
            Gate::Held(_)
        ));
        let timers = timers();
        let reply = answered(&follow_ups, &timers, peer(), "yes", Some("mark")).await;
        assert_eq!(reply, Some("I couldn't do that. The TV is off.".into()));
    }

    fn spoken_asker() -> approvals::Asker {
        approvals::Asker {
            person: "person:mark".into(),
            slug: Some("mark".into()),
            satellite: Some(peer()),
            conversation: None,
            in_chat: false,
        }
    }

    #[test]
    fn the_assistant_cannot_unlock_by_voice_without_a_yes() {
        let follow_ups = FollowUps::default();
        let registry = registry_with(vec![Stub::new("lock", Effect::HardToUndo).0]);
        let message = json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {"name": "lock", "arguments": {"door": "front", "how_sure": "sure"}}
        });
        let asker = spoken_asker();
        let reply =
            hold_hard_to_undo(&registry, &follow_ups, Some(&asker), &message).expect("held");
        assert_eq!(reply["id"], 7);
        assert_eq!(reply["result"]["isError"], false);
        assert!(
            reply["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("waiting_for_yes")
        );
        let held = follow_ups.take_held(peer(), Some("mark")).expect("held");
        assert_eq!(held.calls[0].args, json!({"door": "front"}));
    }

    #[test]
    fn the_assistant_runs_as_before_when_typed_or_not_hard() {
        let follow_ups = FollowUps::default();
        let registry = registry_with(vec![
            Stub::new("acts", Effect::Acts).0,
            Stub::new("lock", Effect::HardToUndo).0,
        ]);
        let typed = approvals::Asker {
            satellite: None,
            ..spoken_asker()
        };
        let call_lock = json!({
            "id": 1,
            "method": "tools/call",
            "params": {"name": "lock", "arguments": {}}
        });
        assert!(hold_hard_to_undo(&registry, &follow_ups, Some(&typed), &call_lock).is_none());
        let asker = spoken_asker();
        let call_acts = json!({
            "id": 2,
            "method": "tools/call",
            "params": {"name": "acts", "arguments": {}}
        });
        assert!(hold_hard_to_undo(&registry, &follow_ups, Some(&asker), &call_acts).is_none());
        let list = json!({"id": 3, "method": "tools/list"});
        assert!(hold_hard_to_undo(&registry, &follow_ups, Some(&asker), &list).is_none());
    }

    #[tokio::test]
    async fn for_turn_is_only_for_spoken_turns() {
        let follow_ups = FollowUps::default();
        let spoken = approvals::ASKER
            .scope(spoken_asker(), async {
                Asking::for_turn(&follow_ups, Instant::now()).is_some()
            })
            .await;
        assert!(spoken);
        let typed = approvals::ASKER
            .scope(
                approvals::Asker {
                    satellite: None,
                    ..spoken_asker()
                },
                async { Asking::for_turn(&follow_ups, Instant::now()).is_some() },
            )
            .await;
        assert!(!typed);
        assert!(Asking::for_turn(&follow_ups, Instant::now()).is_none());
    }

    #[test]
    fn the_spoken_prompt_explains_how_sure() {
        for word in ["how_sure", "sure", "probably", "guessing", "question mark"] {
            assert!(PROMPT.contains(word), "PROMPT is missing {word:?}");
        }
    }
}
