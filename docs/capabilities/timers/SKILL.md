---
name: timers
description: Timers, timer, countdown, alarm, alarms, ringing, chime.
version: 1.1.0
---
# Timers

```yaml
timers:
  set: "set a timer for <n> minutes" | "timer for <n> seconds" | "<n> minute timer" | "<n> hour timer called <name>"
  cancel: "cancel the <name> timer" | "stop the <name> timer"
  stop: "stop" | "stop the timer" | "stop the alarm" | "cancel" | "cancel the timer"
  list: "list my timers" | "what timers do I have"
  remaining: "how long is left" | "how much time is left on the timer" | "how much longer"
  tools:
    set_timer: duration_seconds (ten minutes is 600) and an optional name; rings on the satellite it was set from; spoken requests only
    list_timers: every active timer with id, name, duration, state, remaining seconds
    cancel_timer: by name; cancels every timer sharing that name; 0 means no match
    get_timer_remaining: by name; the soonest when several share it
  notes:
    - a timer request that reaches you is set with set_timer; never answer with the phrasing
    - typed in the chat there is no satellite to ring on: say a timer can only be set by voice
    - units: the fixed phrasing takes whole numbers; set_timer takes any length in seconds ("an hour and a half" is 5400)
    - a name is optional and comes after "called"
    - a finished timer rings with a chime in the room it was set from until stopped; it gives up after 10 minutes
    - "stop" stops a ringing timer first; with none ringing it cancels the soonest timer still counting down;
      with no timer at all it stops the music
    - "how long is left" without a name answers for the soonest timer
    - timers are not reminders at a clock time; no tool takes "at 17:00"
    - an automation can start on a timer finishing (trigger type=timer_fired)
  examples:
    - User: "set a timer for ten minutes. Niles, yeah, start the setting" → set_timer duration_seconds=600
    - User: "10 minute timer called pasta" → set_timer duration_seconds=600 name=pasta
    - User: "how long on the pasta timer?" → get_timer_remaining name=pasta
    - User: "cancel all my timers" → list_timers, then cancel_timer per name
```
