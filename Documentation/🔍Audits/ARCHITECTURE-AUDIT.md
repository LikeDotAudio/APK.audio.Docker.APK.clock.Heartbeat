# 🔍 Architecture audit — CLOCK.Heartbeat (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
The bench metronome: one Rust daemon (`SRC/src/main.rs`, 636 lines, tokio + rumqttc) that publishes eight hour-phase-locked tiers (Milli … Hour) as separate MQTT topics under `APK.audio/System/Missions/Timer/Heartbeat`, switchable per tier, plus a retained status block and an agent heartbeat. Whole repo read (`Cargo.toml`, `build.rs`, `main.rs`, `Docker/*`).

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| Bus (publish) | `<root>/<Tier>` QoS 0 not retained (`bus::beat`), `<root>/Status` and `<root>/Tiers` retained (`bus::retain`), agent heartbeat via `apkaudio_contracts::heartbeat::heartbeat_lwt` | Published Language |
| Bus (subscribe) | `<root>/Enable/+` retained switches written by the OS panel | Customer of the OS shell |
| APK.plugin.SDK (`apkaudio-contracts`) | git tag `sdk-v0.5`, pinned in `Cargo.lock`; image context `SRC/` only | Conformist to Published Language, versioned |
| OS shell (`POD.THIN/OS/Midi/heartbeat/heartbeat-clock.js`) | reads `<root>/Tiers` once its owner switches (handoff); until then the `tier_parity` test compares `tiers.json` with `OS.HEARTBEAT_TIERS` | Published Language (one table, `SRC/tiers.json`) |
| Broker-Mosquitto | `APK_MQTT_HOST=broker` (bridge) or `127.0.0.1` (`docker-compose.host.yml`); external `apk-audio-logs` volume | infrastructure |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 3 | Contracts by SDK tag; the image builds from `SRC/` alone. |
| Boundary Integrity | 3 | `rumqttc` is only in `bus.rs`; scheduling and documents are pure (`tiers.rs`). |
| Duplication Control | 2 | `SRC/tiers.json` is the one table and is published retained; the shell still holds a copy until it reads `<root>/Tiers` (handoff), guarded by the parity test. |
| Testing & Contracts | 3 | 18 tests incl. schema-checked roster beat, tier parity, pure scheduling; one local check `cargo test --locked`. |
| Change management | 3 | Contract upgrades are staged by moving the SDK tag; `--locked` image build. |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good — the clock is honest.** Every period divides `HOUR_MS` (refused by `tiers::parse_table`, tested) and deadlines are recomputed from the wall clock (`tiers::next_edge`), so tiers phase-lock; fast tiers default off.
2. **Good — retention chosen per meaning.** Ticks are events (QoS 0, not retained, `bus::beat`); status and the tier table are state (retained, `bus::retain`); enables are retained switches.

Every other finding of this audit was delivered — see [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).
