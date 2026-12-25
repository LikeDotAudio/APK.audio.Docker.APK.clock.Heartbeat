# CLOCK.Heartbeat

**Read:** [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) · [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md) · [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md) · [Ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

The bench metronome (`apkaudio-heartbeat`) as its own container: `Portal-Heartbeat`, image
`portal-heartbeat:local`. It cuts the hour into tiers — 100 beats, 100 sub-beats per beat, plus the
ordinary second, minute and hour — and fires a `GO` on each tier's own MQTT topic, phase-locked to
the top of the hour. It is the Missions "Timer"; the OS drum kit (`POD.THIN/OS/Midi/heartbeat/`) plays to it.

| | |
|---|---|
| **Recipe** | `Docker/Dockerfile`, `Docker/docker-compose.yml`, `Docker/docker-compose.host.yml` (host-networking overlay) |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.audio.Docker.APK.clock.Heartbeat.git) — the `apkaudio-heartbeat` crate (`main.rs` schedules, `tiers.rs` + `SRC/tiers.json` the one tier table, `bus.rs` the MQTT edge, `self_test.rs`), its own empty `[workspace]`, `apkaudio-contracts` from the APK.plugin.SDK git tag `sdk-v2.5` |
| **Build context** | this stack's `SRC/` alone (`context: ../SRC`), trimmed by `SRC/.dockerignore`; `cargo build --release --locked` |
| **Talks to** | the broker only (`broker:1883` on `apk-audio_default`; `127.0.0.1:1883` under the host overlay, with `APK_MQTT_USERNAME` / `APK_MQTT_PASSWORD` from the shell) |
| **Publishes** | no ports. Mounts the external `apk-audio-logs` volume and sets `/logs/Portal-Heartbeat`, but writes its messages to standard output. Runs as `nobody` (`USER 65534:65534`) |

Started with the portal broker (`POD.databus/DATABUS.Broker.MQTT/Docker/docker-compose.portal-broker.yml`),
which `include:`s this file; `POD.THIN/WEB.Frontend-Assets/SRC/launcher/launch.py` adds the host overlay
after the broker's own. PLAN-3314.01 moved it out of the portal image, which compiled the whole Core
workspace and copied 2.2 GB of Softapps to run this one binary.

## On the bus

Root `APK.audio/System/Missions/Timer/Heartbeat` (`--root` / `APK_HEARTBEAT_ROOT`).

| Topic | Direction | Retained | Payload |
|---|---|---|---|
| `<root>/<Tier>` | out | no | `GO:<edge-in-hour>:<unix-µs>` on every edge |
| `<root>/Status` | out | yes | once a second: `status`, `beat`, `sub`, `second`, `minute`, and per tier `periodMs`, `perHour`, `enabled`, `ticks`. Last will: `{"status":"offline"}` |
| `<root>/Tiers` | out | yes | the tier table from `SRC/tiers.json` (`version`, `hourMs`, `tiers[]` of `name`, `periodMs`, `perHour`, `defaultOn`, `meaning`), restated on every connect — read the periods here instead of restating them |
| `<root>/Enable/<Tier>` | in | yes (written by the Missions panel) | a switch: `1`/`on`/`true`/`go`… or the widget engine's `{"value": …}` wrapper |
| `APK.audio/System/Agents/heartbeat` | out | yes | the contract's `AgentHeartbeat`, every `BEAT_INTERVAL_MS` |
| `APK.audio/System/Protocols/heartbeat/outgoing/selftest`, `…/selftest_run` | in | yes / no | the self-test inputs, answered on this session by `SRC/src/self_test.rs` (engage first, then run) |
| `APK.audio/System/Protocols/heartbeat/incoming/selftest{,_result,_report}` | out | yes | the withdrawal, the verdict and the per-check table (`apkaudio_contracts::self_test`) |

| Tier | Period | Default |
|---|---|---|
| Milli | 1 ms | off |
| Centi | 10 ms | off |
| Frame | 36 ms | off |
| Sub | 360 ms | on |
| Second | 1 s | on |
| Beat | 36 s | on |
| Minute | 60 s | on |
| Hour | 1 h | on |

## Run and test

```bash
cd SRC
cargo test --locked           # THE check (no CI here): 16 tests, pass 2026-10-30
cargo run -- --help           # --host, --port, --root, --client-id, --on TIER, --off TIER
docker build -f ../Docker/Dockerfile .   # the image, from SRC/ alone
docker compose -f 'PODS/POD.THICK/CLOCK.Heartbeat/Docker/docker-compose.yml' up -d --build   # from the repo root
```

The tests hold the roster contract: the beat carries every
field `contracts/schemas/AgentHeartbeat.schema.json` requires (found by `build.rs` via `APK_CONTRACTS_DIR` or a `contracts/` above the crate — the SDK tag ships no schema files; `schema_missing` stands in standalone, and fails where a `contracts/` is there).

## Philosophy

- **A clock is a process, not a tab.** The pulse lives in a scheduled Rust process because a throttled browser `setInterval` "is not a clock, it is a suggestion"; the GUI only flips switches (`SRC/src/main.rs`, module doc).
- **Its own lifetime.** Its own container, not a thread in the orchestrator, so a panel rebuild that restarts the orchestrator does not stop the clock (`Docker/docker-compose.yml`, header) — the Dockers doctrine's "a container is a lifetime".
- **No drift by construction.** Every period divides 3 600 000 ms and each deadline is recomputed from the wall clock, never accumulated, so every tier fires on the same edge at :00:00 (`SRC/tiers.json` refused by `tiers::parse_table` when a period does not divide the hour; `tiers::next_edge`).
- **Opt in to load.** The fast tiers are off by default and an off tier sleeps until switched on rather than waking every edge (`default_on`, `wake: Notify`; PLAN-3319.01).
- **Events are not retained, conclusions are.** `GO` is fire-and-forget at QoS 0; `Status`, the switches and the agent row are retained (`try_publish(..., false/true, ...)`).
- **Say when you are dead.** The last will goes on the same `Status` topic the clock reports on, and the agent row beats so a reader can judge it stale (`set_last_will`, the roster block).
- **Read generously, never guess.** A switch accepts the bare word, a number or the widget wrapper; an unreadable payload leaves the switch where it was (`parse_switch`).
- **One authority per table, published.** `SRC/tiers.json` is the only tier table; the daemon publishes it retained at `<root>/Tiers` and the OS shell reads it there — nothing restates the periods.
- **Keep going on errors.** A broker error is logged and retried every 3 s; there is no `depends_on: broker` (`main` event loop; `Docker/docker-compose.yml`).

Plans for this repo live in the house roadmap, `Documentation/🛣Roadmap/roadmap.htm` in APK.audio.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 2/2 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
