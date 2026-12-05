//! Timers: the driver that rings them and how they are named.

use chrono::Utc;
use niles_core::{Event, EventBus};
use niles_scheduler::{TimerEntry, TimerStore};
use niles_tools::{Tool, ToolDescriptor};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

/// Spawn the timer driver task. Wakes on the soonest pending
/// expiry (`TimerStore::next_expiry`), transitions matching
/// timers from `Pending` → `Ringing`, prints a user-visible
/// `[timer] FIRED` line, and publishes [`Event::TimerFired`]
/// for any future consumer (satellite-alarm playback is
/// XVF3800-blocked, out of scope here).
///
/// The sleep is capped at 1 s — without a notify mechanism, a timer
/// added during a long sleep would otherwise miss its deadline (a 10 s
/// timer set while the driver slept could fire tens of seconds late).
/// Re-checking at least once a second means a freshly-added short timer
/// is at worst ~1 s overdue; the idle poll is negligible CPU.
///
/// Shared by `voice_dispatch` and `serve`.
pub(crate) fn spawn_timer_driver(
    timers: Arc<TimerStore>,
    bus: EventBus,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        use tokio::time::sleep;
        const MAX_SLEEP: std::time::Duration = std::time::Duration::from_secs(1);
        loop {
            let now = Utc::now();
            let sleep_for = match timers.next_expiry() {
                Some(exp) => {
                    let ms = (exp - now).num_milliseconds().max(0) as u64;
                    std::time::Duration::from_millis(ms).min(MAX_SLEEP)
                }
                None => MAX_SLEEP,
            };
            sleep(sleep_for).await;

            let now = Utc::now();
            for entry in timers
                .list()
                .into_iter()
                .filter(|e| e.is_pending() && e.expires_at <= now)
            {
                if let Some(rung) = timers.mark_ringing(entry.id) {
                    println!(
                        "[timer] FIRED {} (peer={}, id={})",
                        timer_label(&rung),
                        rung.origin,
                        rung.id.0,
                    );
                    bus.publish(Event::TimerFired {
                        id: rung.id.0,
                        name: rung.name.clone(),
                        origin: rung.origin,
                    });
                }
            }
        }
    })
}

/// Presentation helper for a timer entry — lives in the binary, not
/// the scheduler, because user-facing strings are a dispatch concern.
pub(crate) fn timer_label(entry: &TimerEntry) -> String {
    timer_label_for(entry.name.as_deref(), entry.duration)
}

/// Shared shape used both before a timer is stored (`TimerSet` dispatch
/// arm — entry not yet built) and after (`stop`/`list`/`fired`).
pub(crate) fn timer_label_for(name: Option<&str>, duration: std::time::Duration) -> String {
    if let Some(n) = name {
        return format!("'{n}' timer");
    }
    let secs = duration.as_secs();
    if secs >= 3600 {
        format!("{} hour timer", secs / 3600)
    } else if secs >= 60 {
        format!("{} minute timer", secs / 60)
    } else {
        format!("{secs} second timer")
    }
}

/// The model's way to start a timer: for the request the fixed phrasing
/// missed. It rings where it was asked, so it exists only on a spoken
/// turn.
pub(crate) struct SetTimer {
    timers: Arc<TimerStore>,
}

impl SetTimer {
    pub(crate) fn new(timers: Arc<TimerStore>) -> Self {
        Self { timers }
    }
}

#[async_trait::async_trait]
impl Tool for SetTimer {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "set_timer".into(),
            description: "Start a countdown timer. It rings with a chime on the satellite it was \
                set from until somebody says stop. Give the whole length in seconds (ten minutes \
                is 600; an hour and a half is 5400), and a name only when the person gave one."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "duration_seconds": { "type": "integer", "minimum": 1, "maximum": 86400 },
                    "name": { "type": "string", "description": "Only when the person named it: 'pasta'." }
                },
                "required": ["duration_seconds"]
            }),
        }
    }

    fn offered(&self) -> bool {
        // A timer rings on a satellite, so it is offered only to a spoken
        // turn.
        crate::approvals::asker()
            .and_then(|a| a.satellite)
            .is_some()
    }

    async fn execute(&self, args: Value) -> niles_tools::Result<Value> {
        // The second wall: the registry runs a built-in without asking
        // `offered`.
        let Some(origin) = crate::approvals::asker().and_then(|a| a.satellite) else {
            return Err(niles_tools::Error::InvalidArgs {
                tool: "set_timer".into(),
                reason: "a timer rings on the satellite it was set from, so it can only be set by \
                    voice"
                    .into(),
            });
        };
        let Some(seconds) = seconds_of(&args).filter(|s| (1..=86_400).contains(s)) else {
            return Err(niles_tools::Error::InvalidArgs {
                tool: "set_timer".into(),
                reason: "a timer is between one second and 24 hours".into(),
            });
        };
        let name = args
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(String::from);
        let duration = Duration::from_secs(seconds);
        // The cap matters: `TimerStore::set` treats an absurd duration as
        // "fire now".
        let id = self.timers.set(duration, name.clone(), origin, Utc::now());
        let label = timer_label_for(name.as_deref(), duration);
        tracing::info!("[{origin}] {label} started by the model (id={})", id.0);
        Ok(json!({"started": label, "duration_seconds": seconds}))
    }
}

/// The length in seconds, however the model wrote it: an integer, a
/// whole float (600.0), or a numeric string ("600").
fn seconds_of(args: &Value) -> Option<u64> {
    let value = args.get("duration_seconds")?;
    if let Some(s) = value.as_u64() {
        return Some(s);
    }
    if let Some(f) = value.as_f64() {
        return (f.fract() == 0.0 && f >= 0.0).then_some(f as u64);
    }
    value.as_str()?.trim().parse().ok()
}

#[cfg(test)]
mod timer_label_tests {
    use super::*;

    use std::time::Duration;

    #[test]
    fn named_timer_ignores_duration() {
        assert_eq!(
            timer_label_for(Some("pasta"), Duration::from_secs(30)),
            "'pasta' timer"
        );
    }

    #[test]
    fn sub_minute_durations_render_in_seconds() {
        // Regression: previously `30s / 60 = 0` gave "0 minute timer".
        assert_eq!(
            timer_label_for(None, Duration::from_secs(30)),
            "30 second timer"
        );
    }

    #[test]
    fn minute_range_renders_in_minutes() {
        assert_eq!(
            timer_label_for(None, Duration::from_secs(60)),
            "1 minute timer"
        );
        assert_eq!(
            timer_label_for(None, Duration::from_secs(8 * 60)),
            "8 minute timer"
        );
    }

    #[test]
    fn hour_range_renders_in_hours() {
        assert_eq!(
            timer_label_for(None, Duration::from_secs(3600)),
            "1 hour timer"
        );
        assert_eq!(
            timer_label_for(None, Duration::from_secs(2 * 3600)),
            "2 hour timer"
        );
    }
}

#[cfg(test)]
mod spawn_timer_driver_tests {
    use super::*;
    use std::net::SocketAddr;
    use std::time::Duration;

    fn localhost() -> SocketAddr {
        "127.0.0.1:9999".parse().unwrap()
    }

    #[tokio::test]
    async fn driver_transitions_expired_timer_and_publishes_event() {
        let timers = Arc::new(TimerStore::new());
        let bus = EventBus::default();
        // Subscribe before spawning — broadcast::Receiver only sees
        // events published after subscription.
        let mut rx = bus.subscribe();
        let id = timers.set(Duration::from_secs(0), None, localhost(), Utc::now());

        let _handle = spawn_timer_driver(Arc::clone(&timers), bus.clone());

        // Deterministic: wait for the event with a generous timeout
        // instead of a fixed sleep that races CI load.
        let event = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("driver did not publish TimerFired within 2s")
            .expect("event bus closed unexpectedly");
        match event {
            Event::TimerFired {
                id: fired_id,
                name,
                origin,
            } => {
                assert_eq!(fired_id, id.0);
                assert_eq!(name, None);
                assert_eq!(origin, localhost());
            }
            other => panic!("expected TimerFired, got {other:?}"),
        }

        let entries = timers.list();
        assert_eq!(entries.len(), 1);
        assert!(
            entries[0].is_ringing(),
            "expected timer {id:?} to be Ringing, got {:?}",
            entries[0].state
        );
    }
}

#[cfg(test)]
mod set_timer_tests {
    use super::*;
    use crate::approvals::{ASKER, Asker};
    use std::net::SocketAddr;

    fn peer() -> SocketAddr {
        "192.168.69.188:51833".parse().unwrap()
    }

    fn spoken() -> Asker {
        Asker {
            person: "person:mark".into(),
            slug: Some("mark".into()),
            satellite: Some(peer()),
            conversation: None,
            in_chat: false,
        }
    }

    #[tokio::test]
    async fn set_timer_starts_a_timer_at_the_satellite_that_asked() {
        let timers = Arc::new(TimerStore::new());
        let tool = SetTimer::new(timers.clone());
        let result = ASKER
            .scope(
                spoken(),
                tool.execute(json!({"duration_seconds": 600, "name": "Pasta"})),
            )
            .await
            .unwrap();
        assert_eq!(result["duration_seconds"], 600);
        let listed = timers.list();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].origin, peer());
        assert_eq!(listed[0].duration, Duration::from_secs(600));
        assert_eq!(listed[0].name.as_deref(), Some("pasta"));
    }

    #[tokio::test]
    async fn set_timer_is_offered_only_by_voice() {
        let tool = SetTimer::new(Arc::new(TimerStore::new()));
        assert!(!tool.offered(), "no asker at all");
        let typed = Asker {
            satellite: None,
            ..spoken()
        };
        assert!(!ASKER.scope(typed, async { tool.offered() }).await);
        assert!(ASKER.scope(spoken(), async { tool.offered() }).await);
    }

    #[tokio::test]
    async fn set_timer_refuses_without_a_satellite() {
        let tool = SetTimer::new(Arc::new(TimerStore::new()));
        let err = tool
            .execute(json!({"duration_seconds": 600}))
            .await
            .unwrap_err();
        assert!(matches!(err, niles_tools::Error::InvalidArgs { .. }));
    }

    #[tokio::test]
    async fn set_timer_takes_a_length_however_it_is_written() {
        let timers = Arc::new(TimerStore::new());
        let tool = SetTimer::new(timers.clone());
        for written in [json!(600), json!(600.0), json!("600")] {
            let result = ASKER
                .scope(spoken(), tool.execute(json!({"duration_seconds": written})))
                .await
                .unwrap();
            assert_eq!(result["duration_seconds"], 600, "{written}");
        }
        assert_eq!(timers.list().len(), 3);
    }

    #[tokio::test]
    async fn set_timer_refuses_no_time_and_more_than_a_day() {
        let tool = SetTimer::new(Arc::new(TimerStore::new()));
        for written in [json!(0), json!(86_401)] {
            let err = ASKER
                .scope(spoken(), tool.execute(json!({"duration_seconds": written})))
                .await
                .unwrap_err();
            assert!(
                matches!(err, niles_tools::Error::InvalidArgs { .. }),
                "{written}"
            );
        }
    }
}
