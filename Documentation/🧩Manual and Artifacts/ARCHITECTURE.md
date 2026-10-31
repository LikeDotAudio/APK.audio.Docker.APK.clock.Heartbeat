# Architecture — CLOCK.Heartbeat

← [Wiki home](../README.md) · topics and tiers are tabled in the [README](../../README.md)

One binary, `apkaudio-heartbeat` (crate `SRC/Cargo.toml`, its own empty `[workspace]`, `apkaudio-contracts` from the APK.plugin.SDK git tag `sdk-v0.5`, `Cargo.lock` pinning that commit). Four files: `main.rs` (CLI, tier tasks, switches), `tiers.rs` (the table from `SRC/tiers.json` and the pure arithmetic — `next_edge`, `go_payload`, `status_doc`, `table_doc`), `bus.rs` (topics, session options and will, publish helpers with their QoS/retain), `self_test.rs`.

## Use

```bash
apkaudio-heartbeat [--host H] [--port P] [--root TOPIC] [--client-id ID] [--on TIER]... [--off TIER]...
```

`--host`/`--port` read `APK_MQTT_HOST`/`APK_MQTT_PORT` (default `127.0.0.1:1883`); `--root` reads `APK_HEARTBEAT_ROOT` (default `APK.audio/System/Missions/Timer/Heartbeat`). Turn a tier on or off at run time by publishing a retained `1`/`0` to `<root>/Enable/<Tier>` — the Missions panel does this.

## Inside

1. **Tiers** — `SRC/tiers.json`, compiled in by `tiers::tiers()` and refused by `parse_table` if a period does not divide the hour, a name repeats or is not one topic level: `Milli 1 ms`, `Centi 10 ms`, `Frame 36 ms`, `Sub 360 ms`, `Second`, `Beat 36 s`, `Minute`, `Hour`; each with `defaultOn`.
2. **State** — one `TierState { enabled, ticks, wake }` per tier, shared via `Arc`.
3. **Connect** — `bus::connect`: `MqttOptions` with credentials from `apkaudio_contracts::broker_auth` and a Last Will `{"status":"offline"}` on `<root>/Status`; subscribe `<root>/Enable/+`.
4. **One task per tier** — `tiers::next_edge` gives the next wall-clock edge in the hour; sleep to it, then `bus::beat` `GO:<edge-in-hour>:<unix-µs>` to `<root>/<Tier>` (QoS 0, not retained). A disabled tier awaits its `Notify` instead.
5. **Status task** — once a second, `tiers::status_doc` retained on `<root>/Status`: position in the hour and per-tier `periodMs`, `perHour`, `enabled`, `ticks`.
6. **Table** — on every ConnAck, `tiers::table_doc` retained on `<root>/Tiers`, so a reader (the OS drum kit) can take the periods from here.
7. **Roster** — the contract's `AgentHeartbeat` (`agent_beat`) retained at `APK.audio/System/Agents/heartbeat` every `BEAT_INTERVAL_MS`.
8. **Self test** — `src/self_test.rs` (MODULE `heartbeat`): `self_test`/`self_test_json` through `apkaudio_contracts::self_test`, and `respond`, which the event loop calls for `…/Protocols/heartbeat/outgoing/selftest{,_run}` because no plugin runner hosts this process.
9. **Event loop** — an `Enable/<Tier>` publish goes through `parse_switch` and flips `enabled`, waking the tier; a connection error sleeps 3 s and retries.

## Tests (`cargo test --locked` in `SRC/`, 18 pass)

`tiers.rs`: the shipped table parses, a bad table is refused, `next_edge` is strictly later and numbered in the hour, the status block and the retained table. `bus.rs`: every topic hangs off the root, `Tiers`/`Status` are not tier names. `the_shell_and_the_daemon_agree_on_every_tier` (against `OS/Midi/heartbeat/heartbeat-clock.js`, located by `build.rs`; `shell_clock_missing` stands in where there is no OS tree), `every_period_divides_the_hour`, `the_published_beat_carries_every_required_field` and `status_and_agent_are_values_the_schema_admits` (against `contracts/schemas/AgentHeartbeat.schema.json`, located by `build.rs` through `APK_CONTRACTS_DIR` or a `contracts/` above the crate; `schema_missing` stands in standalone), and the self-test module's tests.
