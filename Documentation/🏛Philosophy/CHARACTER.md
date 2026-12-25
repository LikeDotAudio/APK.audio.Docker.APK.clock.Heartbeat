# Character — CLOCK.Heartbeat

← [Wiki home](../README.md)

A patient drummer that does one thing, explains why, and remembers each time it was wrong.

## What it cares about

**A real clock.** The module comment (`SRC/src/main.rs:11-14`):

> "a `setInterval` in a tab that the compositor throttles the moment the window is not focused is not a clock, it is a suggestion."

**Cost when idle.** A scar with a number (`main.rs`, tier loop):

> "Milli, Centi and Frame — all off by default — still woke on every edge to find they had nothing to say: about 1 130 wakeups a second and most of this container's 0.57 % of a core, measured on 2026-09-17 (PLAN-3319.01)."

**Truth about itself.** It once was said to publish an agent heartbeat that it did not publish:

> "For a long time this crate was believed to publish one because both things are called a heartbeat — four of `AgentHeartbeat`'s five required fields were absent" (`main.rs`, PLAN-131.04)

So the test reads the schema from disk: "A required-field list restated here would be a third copy and would pass while the other two disagreed."

## Its voice

Start-up lines with a face:

```
💓 apkaudio-heartbeat → <host>:<port>
📡 connected
🎛️  Milli → ON
⚠️  broker: <error>
```

(`main.rs`)

## Odd choices

- **Two worker threads**, not one for each host core: "A metronome is a handful of timer tasks and one MQTT event loop".
- **One last will, spent on the clock.** MQTT gives one will per connection; the agent row has none and a reader uses its age.
- **The table is data, published.** A JavaScript twin once held a copy; a test compared the two. The daemon now publishes the table, and the twin is gone.
- **A late GO is worse than no GO.** The fast tiers drop beats on a stalled socket (`bus.rs`).
- **`Frame` is 36 ms** for ballistic needles: 27.8 Hz, "fast enough to read as motion" (`tiers.json`, `why`).
- The header comment still says "all seven tiers"; the table has eight since `Frame` was added.
