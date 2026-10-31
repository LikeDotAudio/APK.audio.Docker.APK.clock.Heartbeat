# Principles — CLOCK.Heartbeat

The rules the metronome keeps, each with the code that keeps it (in `SRC/src/` unless named). Ecosystem rules are cited, not copied: [Dockers golden rule — a container is a lifetime](../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Dockers/goldenrule.md), [Bare Metal](../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Bare%20Metal/goldenrule.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **A clock is a process, not a tab.** A throttled browser `setInterval` "is not a clock, it is a suggestion"; the GUI only flips switches. | module doc, lines 11–14 | — |
| **Its own lifetime.** Its own container and stack, so an orchestrator restart cannot stop the clock. | `Docker/docker-compose.yml` header; `Docker/Dockerfile` builds this crate alone | — |
| **No drift by construction.** Every period divides 3 600 000 ms and each deadline is recomputed from the wall clock, never accumulated. | `SRC/tiers.json`, `tiers::parse_table` (refuses a period that does not divide the hour), `tiers::next_edge`; tests in `tiers.rs` and `every_period_divides_the_hour` | — |
| **Opt in to load.** Milli, Centi and Frame are off by default, and an off tier sleeps until switched on instead of waking every edge. | `defaultOn` in `SRC/tiers.json`, `wake: Notify` in `main.rs` | — |
| **Events are not retained, conclusions are.** `GO` is QoS 0, not retained; `Status` and the agent row are retained. | `bus::beat` (QoS 0, not retained); `bus::retain` (Status, Tiers, agent row) | — |
| **Say when you are dead.** A Last Will on the `Status` topic; the agent row beats so a reader can judge it stale. | `bus::options` (`set_last_will`); `agent_beat()` in `main.rs` | — |
| **Read generously, never guess.** A switch accepts the bare word, a number or the widget's `{"value":…}`; an unreadable payload leaves the switch alone. | `parse_switch()` in `main.rs` | — |
| **One authority per table, published.** `SRC/tiers.json` is the tier table; it is published retained at `<root>/Tiers` so readers take it from the daemon. The shell's copy in `POD.THIN/OS/Midi/heartbeat/heartbeat-clock.js` is compared by a test until it reads that topic. | `tiers.rs` (`include_str!("../tiers.json")`), `bus::Topics::table`, the ConnAck branch; `build.rs` + test `the_shell_and_the_daemon_agree_on_every_tier` | The shell still holds a copy (OS repo, handoff filed); without the OS tree only `shell_clock_missing` runs, and that fails where a `POD.THIN` sits beside the crate |
| **Keep going on errors.** A broker error is logged and retried every 3 s; no `depends_on: broker`. | event loop in `main.rs`; `Docker/docker-compose.yml` | — |
| **Build from its own repo, on a tagged contract.** `apkaudio-contracts` comes from the SDK tag `sdk-v0.5`, so a contracts change reaches the clock only when the tag is moved here; the image context is `SRC/` and the build is `--locked`. | `SRC/Cargo.toml`, `SRC/Cargo.lock`, `Docker/Dockerfile`, `Docker/docker-compose.yml` (`context: ../SRC`) | A contract newer than `sdk-v0.5` is not available until the SDK is re-tagged and the pin moved |
