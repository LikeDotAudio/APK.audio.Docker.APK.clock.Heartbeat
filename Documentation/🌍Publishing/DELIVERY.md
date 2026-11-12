# Delivery — CLOCK.Heartbeat

← [Wiki home](../README.md)

## Built

`Docker/Dockerfile`, context this stack's `SRC/` (`context: ../SRC`, `SRC/.dockerignore`): a `rust:1.94-slim-bookworm` stage copies `SRC/`, runs `cargo build --release --locked` (contracts fetched from the SDK tag `sdk-v0.9` that `Cargo.lock` pins, 132cdae) and strips the binary; the `debian:bookworm-slim` runtime runs `apkaudio-heartbeat` as `65534:65534`. Image `portal-heartbeat:local`.

## Runs

Container `Portal-Heartbeat`, compose project `apk-audio`, `restart: unless-stopped`, no ports, logs to the external `apk-audio-logs` volume at `/logs/Portal-Heartbeat`.

- **Normally** with the portal broker: `POD.databus/DATABUS.Broker.MQTT/Docker/docker-compose.portal-broker.yml` `include:`s `Docker/docker-compose.yml`; `POD.THIN/WEB.Frontend-Assets/SRC/launcher/launch.py` adds `Docker/docker-compose.host.yml` (host networking, `127.0.0.1:1883`, broker credentials from the shell).
- **Alone**: `docker compose -f 'PODS/POD.THICK/CLOCK.Heartbeat/Docker/docker-compose.yml' up -d --build` from the root, or `PODS/POD.manager/MANAGER.Docktor/K8/up-stack.sh CLOCK.Heartbeat`.

## Tested

`cd SRC && cargo test --locked` — 16 tests, the one local check (no CI in this repo). `python3 .apk.scripts/smoke.py PODS/POD.THICK/CLOCK.Heartbeat` (root) checks the repo is pushed and `Portal-Heartbeat` is running; results in [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

## Not automated

- No CI; `cargo test --locked` runs by hand. `build.rs` only locates the roster schema. The `agent_roster` tests read `contracts/schemas/` the same way (`$APK_CONTRACTS_DIR`, else a `contracts/` up from the crate); standalone, `schema_missing` stands in.
- No pre-build gate covers it; the image is rebuilt by hand.
- No live URL: its output is MQTT only.

## Delivered from the 2026-10-30 audit

- **Contracts from the SDK tag, image from SRC/ alone** — `SRC/Cargo.toml` takes `apkaudio-contracts` by `git … tag = "sdk-v0.5"` (was a path through NODE.BareMetal's `SRC/contracts` symlink); `Cargo.lock` pins commit f887018; `Docker/docker-compose.yml` builds with `context: ../SRC`, the Dockerfile copies only `SRC/` (no root COPYs); `build.rs` now locates `contracts/schemas/AgentHeartbeat.schema.json` for the roster tests (standalone: `schema_missing`). Verified: `cargo test --locked` (18 pass) in the checkout and in a standalone copy outside it (17 pass, both guards skip), `docker build -f Docker/Dockerfile SRC` succeeds and the binary runs `--help`.
- **One tier table** — `SRC/tiers.json` is the only copy (was `TIERS` in `main.rs`); `src/tiers.rs` compiles it in and refuses a period that does not divide the hour, a duplicate or a non-segment name; it is published retained at `<root>/Tiers` on every connect. The OS shell now reads `<root>/Tiers` (peer session), so the cross-repo `tier_parity` test and build.rs's search for the OS file are retired. Part of the Missions Timer app the OS drum kit plays to.
- **Locked image build** — `cargo build --release --locked` in `Docker/Dockerfile`. Verified by the docker build above.
- **One local check** — `cd SRC && cargo test --locked` (no workflow in this repo; nothing added to the root deploy). README "Run and test".
- **MQTT behind `bus.rs`** — topics, session options/will and the publish helpers (QoS/retain by meaning) live in `src/bus.rs`; the scheduling (`next_edge`, `go_payload`, `until_next_second`) and the documents (`status_doc`, `table_doc`) are pure functions in `src/tiers.rs`, tested without a client (7 new tests).
- **Topic tree documented** (finding 6) — README "On the bus" tables every topic incl. the new `<root>/Tiers`; not a plugin, so no `incoming/api` (kept by design: no runner hosts it, its self test answers on its own session).
- **BM-07 self test** (from the SDK/contracts audit) — already delivered by commit 2c96257 (`src/self_test.rs`, MODULE `heartbeat`, answered on the bus); nothing further.
- **SDK tag `sdk-v0.7`** (8e832fb → f8ef788) — `SRC/Cargo.toml` and `Cargo.lock`; 9a80545 drops the comments that still named a tier twin. Verified 2026-10-31: `cd SRC && cargo test --locked` 16 passed in the checkout, 15 in a `git archive HEAD` copy outside it (the roster-schema guard skips).
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`; `SRC/Cargo.lock` re-resolved minimally against GitHub. Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC` — 15 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 (ROAD-3731: contracts 2.4.0 published) (`0abddb5`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
