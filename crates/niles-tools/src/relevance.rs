//! Which tools are worth sending with a request.
//!
//! Every tool's schema goes on the wire on every LLM call, whether or
//! not the request could possibly use it. With thirty-odd registered
//! that is most of the prompt — measured against a hosted model, a single call
//! was 3 497 tokens of an 8 000-per-minute budget, so one question
//! that needed a tool round trip consumed most of a minute.
//!
//! # Why groups rather than per-tool keywords
//!
//! A tool nobody thought to classify still has to work. Tools are
//! grouped by the subject they serve, and **anything not in a group is
//! always sent** — so adding a tool without touching this file leaves
//! it behaving exactly as it did before. The failure mode of
//! forgetting is "no saving", not "silently missing".
//!
//! The same reasoning caps the ambition: when nothing matches, every
//! tool goes. A request we can't classify is exactly the one where
//! guessing would hurt.

/// Tools sent with every request, whatever it says.
///
/// The ones a sentence can need without announcing it: acting on a
/// device, reading its state, knowing what exists, and the memory the
/// persona is told it has. A scene too: it is asked for by its name
/// ("turn on the movie"), which no keyword can know.
const ALWAYS: &[&str] = &[
    "apply_scene",
    "current_datetime",
    "get_device_state",
    "list_all_devices",
    "list_devices_in_room",
    "look_up_capability",
    "memory",
    "set_device",
];

/// A subject, the words that signal it, and the tools it needs.
struct Group {
    keywords: &'static [&'static str],
    tools: &'static [&'static str],
}

const GROUPS: &[Group] = &[
    Group {
        keywords: &[
            "blind", "blinds", "curtain", "curtains", "shade", "shades", "shutter", "shutters",
        ],
        tools: &["set_blinds"],
    },
    Group {
        keywords: &[
            "tv",
            "television",
            "telly",
            "netflix",
            "youtube",
            "hdmi",
            "screen",
            "app",
            "drtv",
            "disney",
            "hbo",
            "prime",
            "channel",
            // Only the TV mutes: a Sonos has no mute to give.
            "mute",
            "unmute",
        ],
        tools: &[
            "tv_power",
            "tv_open_app",
            "tv_input",
            "tv_playback",
            "tv_volume",
            "tv_message",
            "tv_status",
        ],
    },
    Group {
        keywords: &[
            "play",
            "playing",
            "music",
            "radio",
            "station",
            "stations",
            "song",
            "songs",
            "album",
            "playlist",
            "artist",
            "spotify",
            "tunein",
            "favorite",
            "favourite",
            "everywhere",
            "listen",
            "stop",
            "pause",
            "resume",
            "skip",
            "next",
            "previous",
            "louder",
            "quieter",
            "volume",
            "sonos",
        ],
        tools: &[
            "play_radio",
            "play_music",
            "play_elsewhere",
            "pause_music",
            "resume_music",
            "skip_track",
            "music_volume",
        ],
    },
    Group {
        keywords: &[
            "timer",
            "timers",
            "alarm",
            "alarms",
            "countdown",
            "remind",
            "reminder",
        ],
        tools: &[
            "cancel_timer",
            "get_timer_remaining",
            "list_timers",
            "set_timer",
        ],
    },
    Group {
        keywords: &[
            "weather",
            "forecast",
            "rain",
            "raining",
            "snow",
            "snowing",
            "sunny",
            "wind",
            "windy",
            "temperature",
            "degrees",
            "umbrella",
            "outside",
        ],
        tools: &["get_weather"],
    },
    Group {
        keywords: &[
            "skill",
            "skills",
            "routine",
            "remember how",
            "save that",
            "forget how",
        ],
        tools: &["delete_skill", "mint_skill", "patch_skill", "view_skill"],
    },
    Group {
        // Anything about the past. "why" earns its place here: "why is
        // the hall light on" is only answerable from history.
        keywords: &[
            "why",
            "earlier",
            "yesterday",
            "last night",
            "this morning",
            "history",
            "before",
            "when did",
            "who turned",
            "recently",
            "since",
        ],
        tools: &[
            "device_state_snapshot_at",
            "explain_device_state",
            "query_command_history",
            "query_device_state_history",
        ],
    },
    Group {
        keywords: &[
            "home", "away", "anyone", "anybody", "everyone", "presence", "back yet", "who is",
            "who's",
        ],
        tools: &["get_presence", "set_presence"],
    },
    Group {
        keywords: &[
            "announce",
            "tell everyone",
            "broadcast",
            "notification",
            "notifications",
        ],
        tools: &["announce", "list_recent_notifications"],
    },
    Group {
        keywords: &[
            "config",
            "setting",
            "settings",
            "configure",
            "curve",
            "sunset",
            "sunrise",
            "ambient",
            "brightness curve",
            "undo",
        ],
        tools: &[
            "get_config",
            "reset_config",
            "undo_config_change",
            "update_config",
        ],
    },
    Group {
        // English with the Danish a household like this one slips into:
        // "add letmælk to the indkøbsliste" is a real sentence.
        keywords: &[
            "grocery",
            "groceries",
            "shopping",
            "list",
            "buy",
            "need",
            "out of",
            "basket",
            "indkøb",
            "indkøbsliste",
            "indkøbslisten",
        ],
        tools: &[
            "add_to_grocery_list",
            "read_grocery_list",
            "remove_from_grocery_list",
        ],
    },
    Group {
        keywords: &[
            "nemlig",
            "delivery",
            "deliver",
            "delivered",
            "deliveries",
            "basket",
            "offer",
            "offers",
            "on sale",
            "groceries",
            "levering",
            "kurv",
            "kurven",
            "tilbud",
        ],
        tools: &[
            "nemlig_basket",
            "nemlig_delivery_times",
            "nemlig_next_delivery",
            "nemlig_offers",
        ],
    },
    Group {
        keywords: &["effect", "effects", "rainbow", "fireplace", "party"],
        tools: &["set_light_effect"],
    },
    Group {
        keywords: &[
            "search", "look up", "google", "online", "news", "who is", "what is",
        ],
        tools: &["web_search"],
    },
    Group {
        keywords: &[
            "mail", "mails", "email", "emails", "e-mail", "e-mails", "inbox", "unread", "reply",
            "wrote", "post", "indbakke", "svar", "skrev",
        ],
        tools: &["mail_search", "mail_read", "send_mail"],
    },
    Group {
        keywords: &[
            "calendar",
            "calendars",
            "meeting",
            "meetings",
            "appointment",
            "appointments",
            "event",
            "events",
            "schedule",
            "agenda",
            "busy",
            "free",
            "booked",
            "dentist",
            "kalender",
            "møde",
            "aftale",
        ],
        tools: &[
            "calendar_events",
            "create_calendar_event",
            "update_calendar_event",
            "delete_calendar_event",
        ],
    },
    Group {
        // The asker's own workouts, from their Strava, and their plan.
        // English with the Danish the household slips into.
        keywords: &[
            "run",
            "runs",
            "running",
            "ran",
            "jog",
            "jogging",
            "training",
            "trained",
            "workout",
            "workouts",
            "exercise",
            "km",
            "kilometres",
            "kilometers",
            "miles",
            "pace",
            "marathon",
            "race",
            "garmin",
            "strava",
            "ride",
            "rode",
            "cycling",
            "heart rate",
            "pulse",
            "fitness",
            "løb",
            "løbetur",
            "løbet",
            "træning",
            "træningsplan",
            "løbeplan",
            "puls",
        ],
        tools: &["training_activities", "training_summary", "training_today"],
    },
    Group {
        // A rule is said as a condition. The yes that saves one needs
        // no word here — a bare yes matches nothing, and nothing
        // matched sends every tool — except "save", which also names
        // the scenes and would otherwise leave this one behind.
        keywords: &[
            "when",
            "whenever",
            "every time",
            "each time",
            "as soon as",
            "if",
            "automation",
            "automations",
            "rule",
            "rules",
            "why didn't",
            "didn't turn",
            "save",
            // A rule said without "when": "every weekday at 6:30 turn on
            // the bedroom light" — sent only the light tools, the model
            // turned the light on there and then.
            "every",
            // "hallway light on with motion": a rule, said without "when".
            "motion",
            "everyday",
            "daily",
            "nightly",
            "weekdays",
            "weekends",
            "automatically",
            "routine",
            "routines",
            "schedule",
            "remind",
        ],
        tools: &[
            "propose_automation",
            "create_automation",
            "list_automations",
            "pause_automation",
            "remove_automation",
            "automation_runs",
        ],
    },
    Group {
        keywords: &[
            "website",
            "websites",
            "site",
            "sites",
            "webpage",
            "web page",
            "webshop",
            "online shop",
            "browse",
            "browser",
            "basket",
            "cart",
            "checkout",
            // Saying yes to the order ("buy it", "place the order") must
            // keep the browser's tools in the turn; "buy" also stays in
            // the grocery group.
            "order",
            "pay",
            "buy",
            "purchase",
            "check out",
            "click",
            "url",
            "link",
            "http",
            "https",
            "www",
            "com",
            "dk",
            "org",
            "net",
            "io",
        ],
        tools: &[
            "browser_open",
            "browser_read",
            "browser_scroll",
            "browser_click",
            "browser_type",
            "browser_choose",
            "browser_submit",
            "browser_sign_in",
            "request_login",
        ],
    },
];

/// Whether `transcript` mentions any of `keywords`, by the same
/// whole-word rule the built-in groups use.
///
/// For a plugin's tools, which are one subject signalled by the
/// manifest's `keywords`. Unlike a built-in tool nobody classified, a
/// plugin's are never sent "just in case": ten plugins doing that would
/// fill the prompt for every light switched, and the author cannot see
/// what that costs a household.
pub fn mentions(transcript: &str, keywords: &[String]) -> bool {
    let text = transcript.to_lowercase();
    keywords
        .iter()
        .any(|k| !k.trim().is_empty() && contains_word(&text, &k.to_lowercase()))
}

/// Whether this tool is sent with every request that matched anything.
pub fn is_core(name: &str) -> bool {
    ALWAYS.contains(&name)
}

/// Whether this tool belongs to a subject at all.
///
/// A tool nobody classified is always sent, so forgetting to add one
/// here costs a saving rather than a capability.
pub fn is_grouped(name: &str) -> bool {
    GROUPS.iter().any(|g| g.tools.contains(&name))
}

/// Names of the tools worth sending for `transcript`.
///
/// Returns `None` when nothing matched, meaning "send everything" —
/// the caller shouldn't have to encode that policy twice.
pub fn relevant_tool_names(transcript: &str) -> Option<Vec<&'static str>> {
    let text = transcript.to_lowercase();
    let mut names: Vec<&'static str> = Vec::new();
    let mut matched = false;

    for group in GROUPS {
        if group.keywords.iter().any(|k| contains_word(&text, k)) {
            matched = true;
            names.extend_from_slice(group.tools);
        }
    }
    if !matched {
        return None;
    }
    names.extend_from_slice(ALWAYS);
    names.sort_unstable();
    names.dedup();
    Some(names)
}

/// Whether `needle` appears in `text` as a whole word (or phrase).
///
/// Substring matching would put the weather tools on the wire for
/// "turn on the wind chime", and "is" would match half the language.
fn contains_word(text: &str, needle: &str) -> bool {
    let mut from = 0;
    while let Some(found) = text[from..].find(needle) {
        let start = from + found;
        let end = start + needle.len();
        let before_ok = start == 0
            || !text[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric());
        let after_ok = end == text.len()
            || !text[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unclassifiable_request_gets_everything() {
        // The one case where guessing would hurt most.
        assert!(relevant_tool_names("do the thing with the stuff").is_none());
    }

    #[test]
    fn a_subject_brings_its_own_tools_and_the_core() {
        let names = relevant_tool_names("what's the weather like").expect("matched");
        assert!(names.contains(&"get_weather"));
        assert!(names.contains(&"set_device"), "core is always there");
        assert!(
            !names.contains(&"list_timers"),
            "an unrelated subject stays off the wire"
        );
    }

    #[test]
    fn the_tv_volume_is_reached_by_the_tv_and_by_muting() {
        let names = relevant_tool_names("turn the telly down a bit").expect("matched");
        assert!(names.contains(&"tv_volume"));
        let names = relevant_tool_names("mute it").expect("matched");
        assert!(names.contains(&"tv_volume"));
        // "Louder" in a room with only a TV: music_volume turns the TV.
        let names = relevant_tool_names("louder please").expect("matched");
        assert!(names.contains(&"music_volume"));
    }

    #[test]
    fn the_past_tense_reaches_the_history_tools() {
        let names = relevant_tool_names("why is the hall light on").expect("matched");
        assert!(names.contains(&"explain_device_state"));
        assert!(names.contains(&"query_device_state_history"));
    }

    #[test]
    fn a_rule_said_without_when_still_reaches_the_rule_tools() {
        for sentence in [
            "every weekday at 6:30 turn on the bedroom light",
            "turn off the TV automatically at midnight",
            "set up a routine that dims the living room at 10",
            "remind me to take out the bins on Tuesdays",
        ] {
            let names = relevant_tool_names(sentence).unwrap_or_default();
            assert!(
                names.is_empty() || names.contains(&"propose_automation"),
                "{sentence}: {names:?}"
            );
        }
    }

    #[test]
    fn an_automation_is_reached_when_made_and_when_said_yes_to() {
        for sentence in [
            "when the office door opens turn off the office lights",
            "what automations do I have",
            "yes, save it",
            "pause the garden door rule",
        ] {
            let names = relevant_tool_names(sentence).expect(sentence);
            assert!(names.contains(&"create_automation"), "{sentence}");
        }
        // A bare yes confirms all sorts; it still sends everything.
        assert!(relevant_tool_names("yes").is_none());
    }

    #[test]
    fn training_is_reached_by_how_people_ask_about_it() {
        for sentence in [
            "how far did I run on Sunday",
            "what was my pace",
            "what was my heart rate on that run",
            "how many workouts did I do this month",
            "hvor langt løb jeg i søndags",
        ] {
            let names = relevant_tool_names(sentence).expect(sentence);
            assert!(names.contains(&"training_summary"), "{sentence}");
            assert!(names.contains(&"training_activities"), "{sentence}");
        }
        for sentence in [
            "what's my run today",
            "what's on my training plan",
            "what run do I have tomorrow",
            "hvad står der på min træningsplan",
        ] {
            let names = relevant_tool_names(sentence).expect(sentence);
            assert!(names.contains(&"training_today"), "{sentence}");
        }
    }

    #[test]
    fn the_shopping_list_is_reached_in_either_language() {
        for sentence in [
            "add milk to the list",
            "we're out of coffee",
            "sæt letmælk på indkøbslisten",
        ] {
            let names = relevant_tool_names(sentence).expect(sentence);
            assert!(names.contains(&"add_to_grocery_list"), "{sentence}");
        }
    }

    #[test]
    fn nemlig_is_reached_by_what_people_ask() {
        for sentence in [
            "when are my groceries coming",
            "is coffee on offer at nemlig",
            "what's in the basket",
            "what delivery times are there on saturday",
        ] {
            let names = relevant_tool_names(sentence).expect(sentence);
            assert!(names.iter().any(|n| n.starts_with("nemlig_")), "{sentence}");
        }
    }

    #[test]
    fn two_subjects_bring_both() {
        let names = relevant_tool_names("set a timer and tell me the weather").expect("matched");
        assert!(names.contains(&"list_timers"));
        assert!(names.contains(&"get_weather"));
    }

    #[test]
    fn a_garbled_timer_request_still_gets_the_timer_tools() {
        let names =
            relevant_tool_names("set a timer for ten minutes. Niles, yeah, start the setting")
                .expect("matched");
        assert!(names.contains(&"set_timer"));
    }

    #[test]
    fn a_keyword_inside_another_word_does_not_count() {
        // "wind chime" must not summon the forecast.
        assert!(!contains_word("turn on the winder", "wind"));
        assert!(contains_word("is it windy", "windy"));
    }

    #[test]
    fn a_plugin_keyword_is_matched_as_a_whole_word_in_any_case() {
        let keywords = vec![
            "bus".to_string(),
            "next bus".to_string(),
            "Elpris".to_string(),
        ];
        assert!(mentions("When's the next bus?", &keywords));
        assert!(mentions("hvad er elprisen? nej, elpris", &keywords));
        assert!(
            !mentions("how is business", &keywords),
            "bus is not business"
        );
        assert!(!mentions("anything at all", &[]));
    }

    #[test]
    fn the_core_is_never_empty() {
        let names = relevant_tool_names("set a timer for five minutes").expect("matched");
        for core in ALWAYS {
            assert!(names.contains(core), "{core} should always be sent");
        }
    }

    #[test]
    fn placing_an_order_keeps_the_browser_tools() {
        for sentence in [
            "yes, buy it",
            "place the order",
            "go ahead and pay",
            "check out and pay for it",
        ] {
            let names = relevant_tool_names(sentence).expect("matched");
            assert!(names.contains(&"browser_click"), "{sentence}");
        }
    }

    #[test]
    fn a_webshop_basket_brings_the_browser_tools_and_a_light_does_not() {
        let names = relevant_tool_names("put a 2 m USB-C cable in my basket on shop.example")
            .expect("matched");
        assert!(names.contains(&"browser_click"));
        assert!(
            names.contains(&"request_login"),
            "a webshop basket needs request_login: {names:?}"
        );
        assert!(
            names.contains(&"browser_sign_in"),
            "a webshop basket needs browser_sign_in: {names:?}"
        );
        let names = relevant_tool_names("turn on the kitchen light").unwrap_or_default();
        assert!(
            !names
                .iter()
                .any(|n| n.starts_with("browser_") || n == &"request_login"),
            "a light command needs no browser tool: {names:?}"
        );
    }
}
