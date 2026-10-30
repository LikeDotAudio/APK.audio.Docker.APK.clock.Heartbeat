# Principles — CLOCK.Heartbeat

The rules the metronome keeps, each with the code that keeps it (all in `SRC/src/main.rs` unless named). Ecosystem rules are cited, not copied: [Dockers golden rule — a container is a lifetime](../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Dockers/goldenrule.md), [Bare Metal](../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Bare%20Metal/goldenrule.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **A clock is a process, not a tab.** A throttled browser `setInterval` "is not a clock, it is a suggestion"; the GUI only flips switches. | module doc, lines 11–14 | — |
| **Its own lifetime.** Its own container and stack, so an orchestrator restart cannot stop the clock. | `Docker/docker-compose.yml` header; `Docker/Dockerfile` builds this crate alone | — |
| **No drift by construction.** Every period divides 3 600 000 ms and each deadline is recomputed from the wall clock, never accumulated. | `HOUR_MS` (line 30), `TIERS` (line 46), the tier task loop (lines 246–288); test `every_period_divides_the_hour` (line 517) | — |
| **Opt in to load.** Milli, Centi and Frame are off by default, and an off tier sleeps until switched on instead of waking every edge. | `default_on` in `TIERS` (lines 47–61), `wake: Notify` (lines 175, 262, 420) | — |
| **Events are not retained, conclusions are.** `GO` is QoS 0, not retained; `Status` and the agent row are retained. | `try_publish(…, false, …)` line 286; `try_publish(…, true, …)` lines 333, 386 | — |
| **Say when you are dead.** A Last Will on the `Status` topic; the agent row beats so a reader can judge it stale. | `set_last_will` line 215; `agent_beat()` line 147 | — |
| **Read generously, never guess.** A switch accepts the bare word, a number or the widget's `{"value":…}`; an unreadable payload leaves the switch alone. | `parse_switch()` line 119 | — |
| **One authority per table, checked.** The daemon owns the tier periods; the shell's copy in `POD.THIN/OS/Midi/heartbeat/heartbeat-clock.js` is compared by a test. | `build.rs` finds the file, `include_str!(env!("APK_SHELL_CLOCK"))`, test `the_shell_and_the_daemon_agree_on_every_tier` | The test reads a file in another repo; without it only `shell_clock_missing` runs, and that fails where a `POD.THIN` sits beside the crate |
| **Keep going on errors.** A broker error is logged and retried every 3 s; no `depends_on: broker`. | event loop, line 431; `Docker/docker-compose.yml` | — |
