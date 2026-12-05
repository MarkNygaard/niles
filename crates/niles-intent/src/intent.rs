//! Structured intents produced by the Tier 0 router.

use niles_core::BlindsLevel;
use std::time::Duration;

/// A structured representation of what the user asked for.
///
/// Text fields preserve the user's phrasing (`"living room"`, not
/// `"living_room"`) — the resolution layer maps to canonical
/// identifiers when dispatching.
///
/// `#[non_exhaustive]` so new variants don't break downstream matches.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Intent {
    /// "turn off the kitchen light(s)" / "bedroom lights on"
    LightSet {
        room: String,
        on: bool,
    },

    /// "turn it back on" / "turn them off again" — the thing you just
    /// changed, whatever it was.
    ///
    /// Resolved from what this room last acted on. The most natural
    /// follow-up there is, and without it every one costs an LLM call.
    LightSetLast {
        on: bool,
    },

    /// "what time is it" / "what day is it" / "what's the date".
    ///
    /// Deterministic questions with deterministic answers, asked often.
    /// Tier 1 can answer them now that the prompt carries the clock, but
    /// it costs a round trip to say something a `strftime` knows.
    DateTimeQuery {
        /// True for "what day/date", false for "what time".
        date: bool,
    },

    /// "I am Mark" / "this is Mark" — teach Niles this voice.
    ///
    /// The utterance that carried the intent is itself the sample, so
    /// enrolling costs nothing extra: an embedding is already extracted
    /// from every turn in order to recognise it.
    EnrollSpeaker {
        name: String,
    },

    /// "who am I" / "what's my name" — say who Niles thinks is
    /// speaking.
    ///
    /// Tier 0 because the answer is already in hand: the voice print is
    /// matched in parallel with transcription, so by the time this
    /// intent exists the name does too. Sending it to a language model
    /// would be paying a round trip to be told something Niles was
    /// already holding — and it would go unanswered whenever the model
    /// is unreachable, which is exactly when somebody is most likely to
    /// be asking whether the house still knows them.
    WhoAmI,

    /// "turn off all the lights" / "everything off" — whole-home set.
    /// No room means dispatch fans out to every device satisfying
    /// `Device::is_light()`.
    LightSetAll {
        on: bool,
    },

    /// "close the living room blinds", "open the blinds halfway", "set
    /// the office blind to 40%". `room` is as said; none means the room
    /// the satellite is in, unless `everywhere` ("close all the blinds").
    /// `level` is `Exact(0)` shut to `Exact(100)` open; `Open` — a plain
    /// "open" — is not a position: it resolves per blind at dispatch,
    /// against the config's normal open level and each blind's position.
    BlindsSet {
        room: Option<String>,
        everywhere: bool,
        level: BlindsLevel,
    },

    /// "dim the kitchen lights to 30%" / "set the bedroom light to 50 percent"
    ///
    /// `percent` is `0..=100`. The router rejects values outside that
    /// range so the caller never has to clamp.
    LightDim {
        room: String,
        percent: u8,
    },

    /// "brighter" / "kitchen lights dimmer" / "make the kitchen
    /// brighter" — step current brightness by `delta_percent` (positive
    /// = brighter). Dispatch reads current average brightness of
    /// targeted devices, applies the step, and clamps to 0..=100.
    LightStep {
        room: String,
        delta_percent: i16,
    },

    /// "warmer" / "kitchen lights cooler" / "make the kitchen
    /// warmer" — step current color temperature by `delta_kelvin`
    /// (positive = cooler / higher K). Dispatch reads current average
    /// kelvin of targeted devices, applies the step, and clamps to
    /// 2000..=6500.
    LightKelvinStep {
        room: String,
        delta_kelvin: i16,
    },

    /// "warm white" / "cool white" / "daylight" — set absolute
    /// color temperature to a named-white value.
    ///
    /// Router emits 2200 K for warm white, 4000 K for cool white,
    /// 5500 K for daylight. Dispatch clamps to 2000..=6500.
    LightKelvinSet {
        room: String,
        kelvin: u16,
    },

    /// "turn on the floor lamp" / "turn off the ceiling light"
    ///
    /// Device-name-targeted variant for single-device control.
    DeviceSet {
        device_id: niles_core::DeviceId,
        on: bool,
    },

    /// "dim the floor lamp to 30%" / "set the ceiling light to 50 percent"
    ///
    /// Device-name-targeted dim, same percent range as `LightDim`.
    DeviceDim {
        device_id: niles_core::DeviceId,
        percent: u8,
    },

    /// "back to normal" / "normal lights" (whole-home) or
    /// "back to normal in <room>" / "<room> back to normal" (room-scoped).
    ClearManualMode {
        /// `None` = clear flags for *every* device in the registry.
        /// `Some(s)` = clear flags only for devices in that room. The
        /// raw room string is passed through; canonicalization happens
        /// at dispatch time (same pattern as `LightSet { room }`).
        room: Option<String>,
    },

    /// "save this as <name>" / "save <room> as <name>" / "save <name>"
    SceneSave {
        /// The scene name as the user said it. Canonicalization
        /// (lowercase, whitespace -> underscore) happens at dispatch
        /// time in `SceneStore::save`.
        name: String,
        /// `None` = whole-home snapshot.
        /// `Some(s)` = restrict to that room. Same raw-string contract
        /// as `LightSet { room }` — canonicalize via
        /// `intent_room_to_canonical` at dispatch time.
        room: Option<String>,
    },

    /// "apply <name>" / "<name> scene" / "scene <name>" — matched
    /// only when the transcript uses an explicit scene-recall phrasing.
    /// Bare `<name>` is intentionally rejected at the router level.
    SceneApply {
        name: String,
        /// "cosy in the living room": only that room's lights from the
        /// scene. Raw, like `SceneSave { room }`.
        room: Option<String>,
    },

    /// "list my scenes" / "what scenes do I have" / "list scenes" /
    /// "show me my scenes"
    SceneList,

    /// "delete the kitchen evening scene" / "remove kitchen evening
    /// scene" / "delete scene kitchen evening" / "remove scene kitchen
    /// evening". `name` is the raw user-said name; `SceneStore::delete`
    /// canonicalizes.
    SceneDelete {
        name: String,
    },

    /// "pause the living room" / "pause music in the kitchen"
    MediaPause {
        room: String,
    },

    /// "play the kitchen" / "resume music in the living room"
    MediaPlay {
        room: String,
    },

    /// "turn off the TV" / "turn the television on".
    TvPower {
        on: bool,
    },

    /// "put on Netflix on the TV" — an app by the name said.
    TvOpen {
        app: String,
    },

    /// "switch the TV to HDMI 2" — an input by the name said.
    TvInput {
        input: String,
    },

    /// "pause the TV" / "play the TV": what an app on it is playing.
    TvPlayback {
        play: bool,
    },

    /// "set the TV volume to 20": the TV's sound, which is the Sonos
    /// in its room when it has one.
    TvVolumeSet {
        percent: u8,
    },

    /// "turn the TV up" / "TV volume down".
    TvVolumeStep {
        delta: i16,
    },

    /// "mute the TV" / "unmute the TV".
    TvMute {
        mute: bool,
    },

    /// "stop the music" with no room: the music where it was said, the
    /// whole group it plays in — or, nothing playing there, the music
    /// playing anywhere else. The TV is not the music.
    StopMusic,

    /// "play the radio" / "play P4 on the radio in the kitchen". No
    /// station: the one this room last had. No room: where it was said.
    PlayRadio {
        station: Option<String>,
        room: Option<String>,
    },

    /// "play John Mayer in the kitchen" — something to find and play.
    /// Plain "play X" arrives as [`Intent::MediaPlay`], because only the
    /// dispatcher knows whether X is a room. `spotify` when that was
    /// said: Spotify only, its best match.
    PlayMusic {
        query: String,
        room: Option<String>,
        spotify: bool,
    },

    /// "play it in the kitchen too" / "play it everywhere": what plays
    /// here, spread to another room, or (`None`) to every room.
    PlayElsewhere {
        room: Option<String>,
    },

    /// "set the kitchen volume to 30%" / "living room volume to 40 percent"
    MediaVolumeSet {
        room: String,
        percent: u8,
    },

    /// "volume up in the kitchen" / "kitchen volume down"
    MediaVolumeStep {
        room: String,
        delta: i16,
    },

    /// Skip forward to the next track on the in-room Sonos.
    MediaNext {
        room: String,
    },

    /// Skip back to the previous track on the in-room Sonos.
    MediaPrevious {
        room: String,
    },

    /// "set a timer for 5 minutes" / "5 minute timer" / "10 minute timer called pasta"
    TimerSet {
        duration: Duration,
        name: Option<String>,
    },

    /// "cancel the pasta timer" / "stop the pasta timer" — named
    /// cancellation. `name` is the raw user-said name; `TimerStore`
    /// canonicalizes (trim + ASCII lowercase + whitespace -> `_`).
    TimerCancel {
        name: String,
    },

    /// "list my timers" / "what timers do I have"
    TimerList,

    /// "how long is left on the timer" / "how much time is left" —
    /// query the remaining time on the soonest pending timer.
    TimerRemaining,

    /// Acknowledgments used to stop an in-progress alarm.
    Stop,
    Cancel,

    /// "never mind" / "forget it" / "cancel that": drop what Niles is in
    /// the middle of answering. Its own words, because a bare "stop" and
    /// "cancel" already belong to the timer, the alarm and the music.
    NeverMind,

    /// "what's the weather" / "will it rain tomorrow" — the forecast for
    /// home, in a sentence.
    ///
    /// Somewhere else ("the weather in Paris") is the LLM's: it has to
    /// be looked up first, and the tool that does that is the LLM's.
    WeatherQuery {
        day: ForecastDay,
        /// Asked about rain specifically, so the answer is yes or no.
        rain: bool,
    },

    /// "what's the temperature in the bedroom" / "how warm is it in here".
    ///
    /// `room` is as said; `None` is the room the satellite is in, and
    /// `"everywhere"` is every zone — on each heating intent below.
    HeatingQuery {
        room: Option<String>,
    },

    /// "set the living room to 21 degrees" / "set the heating to 21".
    HeatingSet {
        room: Option<String>,
        /// Tenths of a degree Celsius, so the enum stays `Eq`: 215 is 21.5°.
        tenths: u16,
    },

    /// "turn the heating up" — a degree either way.
    HeatingStep {
        room: Option<String>,
        up: bool,
    },

    /// "turn off the heating".
    HeatingOff {
        room: Option<String>,
    },

    /// "put the heating back on the schedule" / "turn the heating on".
    HeatingResume {
        room: Option<String>,
    },
}

/// Which day a forecast question is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForecastDay {
    Today,
    Tomorrow,
}
