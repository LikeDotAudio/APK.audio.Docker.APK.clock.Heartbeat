# Delivery — CLOCK.Heartbeat

← [Wiki home](../README.md)

## Built

`Docker/Dockerfile`, context the monorepo root (`../../../..`): a `rust:1.94-slim-bookworm` stage copies `contracts/rust` and `contracts/tokens` into `PODS/POD.THICK/NODE.BareMetal/SRC/contracts/` and this `SRC/`, runs `cargo build --release` and strips the binary; the `debian:bookworm-slim` runtime runs `apkaudio-heartbeat` as `65534:65534`. Image `portal-heartbeat:local`.

## Runs

Container `Portal-Heartbeat`, compose project `apk-audio`, `restart: unless-stopped`, no ports, logs to the external `apk-audio-logs` volume at `/logs/Portal-Heartbeat`.

- **Normally** with the portal broker: `POD.databus/DATABUS.Broker.MQTT/Docker/docker-compose.portal-broker.yml` `include:`s `Docker/docker-compose.yml`; `POD.THIN/WEB.Frontend-Assets/SRC/launcher/launch.py` adds `Docker/docker-compose.host.yml` (host networking, `127.0.0.1:1883`, broker credentials from the shell).
- **Alone**: `docker compose -f 'PODS/POD.THICK/CLOCK.Heartbeat/Docker/docker-compose.yml' up -d --build` from the root, or `PODS/POD.manager/MANAGER.Docktor/K8/up-stack.sh CLOCK.Heartbeat`.

## Tested

`cd SRC && cargo test --offline` — 11 tests. `python3 .apk.scripts/smoke.py PODS/POD.THICK/CLOCK.Heartbeat` (root) checks the repo is pushed and `Portal-Heartbeat` is running; results in [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

## Not automated

- No CI; the tests run only by hand. `build.rs` looks for the OS drum kit's tier table (`$APK_OS_DIR`, else `POD.THIN/OS` up from the crate); where there is none the crate still compiles and the tier comparison is replaced by `shell_clock_missing`. The `agent_roster` tests still read `contracts/schemas/` at the monorepo root.
- No pre-build gate covers it; the image is rebuilt by hand.
- No live URL: its output is MQTT only.
