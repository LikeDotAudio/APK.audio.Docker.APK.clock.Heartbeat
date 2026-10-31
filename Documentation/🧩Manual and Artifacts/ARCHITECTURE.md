# Architecture — CLOCK.Heartbeat

← [Wiki home](../README.md) · topics and tiers are tabled in the [README](../../README.md)

One binary, `apkaudio-heartbeat`, one file: `SRC/src/main.rs` (crate `SRC/Cargo.toml`, its own empty `[workspace]`, depending on `apkaudio-contracts` at `NODE.BareMetal/SRC/contracts/rust`).

## Use

```bash
apkaudio-heartbeat [--host H] [--port P] [--root TOPIC] [--client-id ID] [--on TIER]... [--off TIER]...
```

`--host`/`--port` read `APK_MQTT_HOST`/`APK_MQTT_PORT` (default `127.0.0.1:1883`); `--root` reads `APK_HEARTBEAT_ROOT` (default `APK.audio/System/Missions/Timer/Heartbeat`). Turn a tier on or off at run time by publishing a retained `1`/`0` to `<root>/Enable/<Tier>` — the Missions panel does this.

## Inside

1. **Tiers** — `TIERS` (line 46): `Milli 1 ms`, `Centi 10 ms`, `Frame 36 ms`, `Sub 360 ms`, `Second`, `Beat 36 s`, `Minute`, `Hour`; each with `default_on`.
2. **State** — one `TierState { enabled, ticks, wake }` per tier (line 175), shared via `Arc`.
3. **Connect** (`main`, line 183) — `MqttOptions` with a Last Will `{"status":"offline"}` on `<root>/Status`; subscribe `<root>/Enable/+` (line 226).
4. **One task per tier** — sleep to the next wall-clock edge in the hour, then publish `GO:<edge-in-hour>:<unix-µs>` to `<root>/<Tier>` (QoS 0, not retained). A disabled tier awaits its `Notify` instead.
5. **Status task** — once a second, retained JSON on `<root>/Status`: position in the hour and per-tier `periodMs`, `perHour`, `enabled`, `ticks`.
6. **Roster** — the contract's `AgentHeartbeat` (`agent_beat`, line 147) retained at `APK.audio/System/Agents/heartbeat` every `BEAT_INTERVAL_MS`.
7. **Self test** — `src/self_test.rs` (MODULE `heartbeat`): `self_test`/`self_test_json` through `apkaudio_contracts::self_test`, and `respond`, which the event loop calls for `…/Protocols/heartbeat/outgoing/selftest{,_run}` because no plugin runner hosts this process.
7. **Event loop** — an `Enable/<Tier>` publish goes through `parse_switch` and flips `enabled`, waking the tier; a connection error sleeps 3 s and retries.

## Tests (`cargo test --offline` in `SRC/`, 4 pass)

`the_shell_and_the_daemon_agree_on_every_tier` (against `OS/Midi/heartbeat/heartbeat-clock.js`, located by `build.rs`; `shell_clock_missing` stands in where there is no OS tree), `every_period_divides_the_hour`, `the_published_beat_carries_every_required_field` and `status_and_agent_are_values_the_schema_admits` (against `contracts/schemas/AgentHeartbeat.schema.json`).
