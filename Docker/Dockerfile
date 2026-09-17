# APK.audio — heartbeat image: apkaudio-heartbeat and nothing else.
#   docker compose -f 'APK:PODS/POD:APK/APK:clock:Heartbeat/Docker/docker-compose.yml' build
# ⚠️ The build context is the REPO ROOT (`context: ../../../..` from this
#    stack's compose file), because the crate's one path dependency,
#    apkaudio-contracts, lives at <repo>/contracts — outside the node. Every COPY
#    below is repo-root-relative, and the ignore list that trims that context is
#    <repo>/.dockerignore — the one file BOTH builders read. Compose builds with
#    the daemon's BuildKit here and would also take a `Dockerfile.dockerignore`
#    beside this file, but a plain `docker build` (no buildx installed) is the
#    legacy builder, which reads `<context>/.dockerignore` only.
#
# ITS OWN STACK, NOT A SERVICE OF THE WEBPORTAL: every container gets a folder
# at the pod root, and the source it builds stays where the other builds of it
# already look (APK:BareMetal/SRC/Core). This folder holds the recipe only.
#
# WHY ITS OWN FILE. It used to build the portal Dockerfile: the whole Core
# workspace (orchestrator, pyo3, every protocol plugin), and a runtime stage that
# copied APK:FrontEnd, APK:OS, the 2.2 GB of APK:Softapps and the BareMetal tree
# — to run one binary with four dependencies that talks only to the broker. The
# image measured 1.73 GB. PLAN-3314.01.
#
# OUT OF THE WORKSPACE, ON PURPOSE. The crate is copied to a folder with no
# Cargo.toml above it, so cargo builds it standalone and never loads the other
# workspace members' manifests — which is what would drag the plugins, the
# Softapps DataMigration crate and pyo3 back into the context. Core's Cargo.lock
# comes along as the crate's own, so every version is the one the workspace
# already resolved; cargo prunes the entries this crate does not use (which is
# also why there is no --locked: the pruning is a lockfile edit).

# ---------- build ----------
FROM rust:1.94-slim-bookworm AS build

WORKDIR /src

# Not under a colon: cargo prepends <target-dir>/*/deps to LD_LIBRARY_PATH, where
# `:` is the separator (see the note in APK:BareMetal's Dockerfile).
ENV CARGO_TARGET_DIR=/src/target

# The destinations mirror the relative path in the crate's manifest —
# `../../contracts/rust` from node/Core/heartbeat is node/contracts/rust — so
# the manifest builds unedited. contracts/tokens rides along because tokens.rs
# compiles brand.json in with include_str!.
COPY ["contracts/rust",   "./node/contracts/rust"]
COPY ["contracts/tokens", "./node/contracts/tokens"]
COPY ["APK:PODS/POD:APK/APK:BareMetal/SRC/Core/CLOCK:metronome:HEARTBEAT", "./node/Core/heartbeat"]
COPY ["APK:PODS/POD:APK/APK:BareMetal/SRC/Core/Cargo.lock", "./node/Core/heartbeat/Cargo.lock"]

RUN cargo build --release --manifest-path node/Core/heartbeat/Cargo.toml \
    && strip /src/target/release/apkaudio-heartbeat

# ---------- runtime ----------
# No python, no ALSA, no trees: the metronome reads the clock and writes MQTT.
# ca-certificates for a broker reached over TLS; nothing else is needed.
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=build /src/target/release/apkaudio-heartbeat /usr/local/bin/apkaudio-heartbeat

# Nobody: it opens one outbound socket and writes its log under /logs.
USER 65534:65534

CMD ["apkaudio-heartbeat"]
