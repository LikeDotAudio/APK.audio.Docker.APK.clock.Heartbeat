# Contracts — CLOCK.Heartbeat

← [Wiki home](../README.md)

## MQTT topics

Root: `APK.audio/System/Missions/Timer/Heartbeat` (`--root`, `APK_HEARTBEAT_ROOT`; `SRC/src/main.rs:66-67`).

| Topic | Direction | QoS | Retained | Payload | Kept at |
|---|---|---|---|---|---|
| `<root>/<Tier>` | publish | 0 | no | `GO:<edge-in-hour>:<unix-µs>` | `bus.rs` `beat`, `tiers.rs` `go_payload` |
| `<root>/Status` | publish, 1/s | 1 | yes | `status`, `root`, `unixMs`, `beat`, `sub`, `second`, `minute`, `tiers{<Tier>: periodMs, perHour, meaning, enabled, ticks}` | `tiers.rs` `status_doc` |
| `<root>/Status` | last will | 1 | yes | `{"status":"offline","root":…}` | `bus.rs` `options` |
| `<root>/Tiers` | publish on each ConnAck | 1 | yes | `{"version":1,"hourMs":3600000,"tiers":[{name,periodMs,perHour,defaultOn,meaning}]}` | `tiers.rs` `table_doc` |
| `<root>/Enable/<Tier>` | subscribe (`Enable/+`) | 1 | set by the writer | bare word, number, bool, or `{"value": …}` | `main.rs` `parse_switch` |
| `APK.audio/System/Agents/heartbeat` | publish every `BEAT_INTERVAL_MS` | 1 | yes | contract type `AgentHeartbeat` (no last will) | `main.rs` `agent_beat` |
| `APK.audio/System/Protocols/heartbeat/outgoing/selftest`, `…/selftest_run` | subscribe | 1 | — | engage, then run with depth `self`/`bus`/`device`/`all`; a retained run is ignored | `self_test.rs` `respond` |
| `APK.audio/System/Protocols/heartbeat/incoming/selftest{,_result,_report}` | publish | 1 | per report | withdrawal, verdict, check table | `apkaudio_contracts::self_test` |

Switch words: on = `1 on true go yes enabled`; off = `0 off false stop no disabled`. Other payloads change nothing.

## Command line and environment

| Flag | Environment | Default |
|---|---|---|
| `--host` | `APK_MQTT_HOST` | `127.0.0.1` |
| `--port` | `APK_MQTT_PORT` | contract `MQTT_DEFAULT_PORT` |
| `--root` | `APK_HEARTBEAT_ROOT` | see above |
| `--client-id` | — | `apkaudio-heartbeat` |
| `--on TIER`, `--off TIER` | — | repeatable; applied before retained switches |
| — | `APK_MQTT_USERNAME`, `APK_MQTT_PASSWORD` | through `apkaudio_contracts::broker_auth` |
| — | `APK_CONTRACTS_DIR` | build/test only: where `schemas/AgentHeartbeat.schema.json` is |

Compose also sets `APKAUDIO_LOG_DIR=/logs/Portal-Heartbeat`; the source of this crate does not read it.

## File format: `SRC/tiers.json`

`{"version", "about", "tiers": [{"name", "periodMs", "defaultOn", "meaning", "why"?}]}`. `parse_table` (`tiers.rs`) refuses: no tiers, a name that is not one topic level or is repeated, a period that is zero or does not divide 3 600 000 ms, a missing `defaultOn`.

## Container

Image `portal-heartbeat:local`, container `Portal-Heartbeat`, compose project `apk-audio`, no ports, user `65534:65534`, volume `apk-audio-logs` at `/logs`, `restart: unless-stopped`, no `depends_on`. `docker-compose.host.yml` sets `network_mode: host` and the loopback broker.

## Shared contracts

`apkaudio-contracts` from `APK.plugin.SDK` tag `sdk-v2.5` (`SRC/Cargo.toml`): topic grammar, `AgentHeartbeat`, `self_test`, `agent_state`, `broker_auth`, `time`.

## Names in the source that are not contracts

The source holds these names. Each one is not a contract, for the reason given.

| Name | File and line | Why |
|---|---|---|
| `APK.audio/System/Missions/Timer/Heartbeat/Beat` | `SRC/src/bus.rs:99` | test value in unit test code: instance of pattern `APK.audio/System/Missions/Timer/Heartbeat/<Tier>` |
