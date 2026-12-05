//! What calling a tool does to the house: on a spoken turn, whether the
//! model says how sure it is, and whether Niles asks before running it.

/// What a call does to the house, which on a spoken turn decides whether
/// the model says how sure it is and whether Niles asks first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Effect {
    /// Changes nothing; runs as called.
    Reads,
    /// Changes something a person can put back (a light, a timer, the
    /// music); runs when the model is sure.
    Acts,
    /// A lock or an alarm; always asked about first.
    HardToUndo,
    /// Holds itself for the person's yes on a card, like an Ask-first
    /// tool or a mail; runs as called, so it is never asked about twice.
    AsksFirst,
}

/// The fast model's built-in tools that only read. `propose_automation`
/// is here because the rule is saved by a spoken yes in
/// `answer_to_proposal`, never by the call; escalation is control flow
/// between tiers, not a change to the house. Anything not listed acts:
/// an unlisted tool costs a few tokens of schema, never an action on a
/// guess.
const READS: &[&str] = &[
    "current_datetime",
    "device_state_snapshot_at",
    "explain_device_state",
    "get_device_state",
    "list_all_devices",
    "list_devices_in_room",
    "query_command_history",
    "query_device_state_history",
    "tv_status",
    "get_timer_remaining",
    "list_timers",
    "get_config",
    "get_presence",
    "get_weather",
    "image_search",
    "list_recent_notifications",
    "look_up_capability",
    "read_page",
    "view_skill",
    "list_skills",
    "web_search",
    "automation_runs",
    "list_automations",
    "propose_automation",
    "nemlig_basket",
    "nemlig_delivery_times",
    "nemlig_next_delivery",
    "nemlig_offers",
    "read_grocery_list",
    "calendar_events",
    "mail_read",
    "mail_search",
    "training_activities",
    "training_summary",
    "training_today",
    crate::escalate::ESCALATE_TOOL_NAME,
];

/// What a built-in tool does, known by name. A tool nobody listed acts:
/// the failure mode of forgetting is a question too many, never an
/// action on a guess.
#[must_use]
pub fn of_builtin(name: &str) -> Effect {
    if READS.contains(&name) {
        Effect::Reads
    } else {
        Effect::Acts
    }
}

/// The words that make a call hard to undo. They are whole words, so a
/// clock is not a lock; and a status read that mentions a lock is asked
/// about too, because missing an unlock is worse than one question too
/// many.
const HARD_TO_UNDO: &[&str] = &[
    "lock",
    "locks",
    "locked",
    "locking",
    "unlock",
    "unlocks",
    "unlocked",
    "unlocking",
    "deadbolt",
    "alarm",
    "alarms",
    "arm",
    "arms",
    "armed",
    "arming",
    "disarm",
    "disarms",
    "disarmed",
    "disarming",
];

/// What a tool Niles did not write does, worked out from its words:
/// hard to undo when its name or description mentions a lock or an
/// alarm, otherwise acting.
#[must_use]
pub fn by_its_words(name: &str, description: &str) -> Effect {
    let hard = words(name)
        .into_iter()
        .chain(words(description))
        .any(|w| HARD_TO_UNDO.contains(&w.as_str()));
    if hard {
        Effect::HardToUndo
    } else {
        Effect::Acts
    }
}

/// The words of `text`: split on every non-alphanumeric character and at
/// each lowercase-to-uppercase boundary (`HassLockUnlock` is
/// `hass lock unlock`), lowercased.
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut prev_lower = false;
    for ch in text.chars() {
        if !ch.is_alphanumeric() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current).to_lowercase());
            }
            prev_lower = false;
            continue;
        }
        if ch.is_uppercase() && prev_lower && !current.is_empty() {
            out.push(std::mem::take(&mut current).to_lowercase());
        }
        prev_lower = ch.is_lowercase();
        current.push(ch);
    }
    if !current.is_empty() {
        out.push(current.to_lowercase());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_that_reads_is_known_by_name() {
        assert_eq!(of_builtin("get_weather"), Effect::Reads);
        assert_eq!(
            of_builtin(crate::escalate::ESCALATE_TOOL_NAME),
            Effect::Reads
        );
    }

    #[test]
    fn a_tool_nobody_listed_acts() {
        assert_eq!(of_builtin("set_timer"), Effect::Acts);
        assert_eq!(of_builtin("set_device"), Effect::Acts);
        assert_eq!(of_builtin("brand_new_tool"), Effect::Acts);
    }

    #[test]
    fn unlocking_and_disarming_are_hard_to_undo() {
        assert_eq!(
            by_its_words("yale_unlock_door", "Opens the front door"),
            Effect::HardToUndo
        );
        assert_eq!(
            by_its_words("ajax_mode", "Arm or disarm the house alarm"),
            Effect::HardToUndo
        );
        assert_eq!(by_its_words("HassLockUnlock", ""), Effect::HardToUndo);
    }

    #[test]
    fn a_clock_is_not_a_lock() {
        assert_eq!(
            by_its_words("kitchen_clock", "Shows the time on the clock"),
            Effect::Acts
        );
        assert_eq!(
            by_its_words("blocklist_add", "Adds a site to the blocklist"),
            Effect::Acts
        );
    }
}
