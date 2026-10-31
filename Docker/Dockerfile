# APK.audio — heartbeat image: apkaudio-heartbeat and nothing else.
#   docker compose -f 'PODS/POD.THICK/CLOCK.Heartbeat/Docker/docker-compose.yml' build
#   docker build -f PODS/POD.THICK/CLOCK.Heartbeat/Docker/Dockerfile PODS/POD.THICK/CLOCK.Heartbeat/SRC
# THE BUILD CONTEXT IS THIS STACK'S SRC/ AND NOTHING ELSE (`context: ../SRC`
# from this stack's compose file). apkaudio-contracts comes from the
# APK.plugin.SDK git tag named in SRC/Cargo.toml, so nothing outside SRC/ is
# copied: no repo-root context, no contracts/ COPY, no symlink to chase. Until
# 2026-10-30 the context was the checkout root and the crate reached contracts
# through NODE.BareMetal's `SRC/contracts` symlink (audit #1). The ignore list is
# SRC/.dockerignore (target/ stays out).
#
# ITS OWN STACK, NOT A SERVICE OF THE WEBPORTAL: every container gets a repo
# at the pod root, recipe in Docker/ and source in SRC/ — the crate left
# APK:BareMetal/SRC/Core for this stack's SRC/, and left Core's member list.
#
# WHY ITS OWN FILE. It used to build the portal Dockerfile: the whole Core
# workspace (orchestrator, pyo3, every protocol plugin), and a runtime stage that
# copied APK:FrontEnd, APK:OS, the 2.2 GB of APK:Softapps and the BareMetal tree
# — to run one binary with four dependencies that talks only to the broker. The
# image measured 1.73 GB. PLAN-3314.01.
#
# OUT OF THE WORKSPACE, ON PURPOSE. SRC/Cargo.toml carries an empty
# `[workspace]`, so cargo builds it standalone and never loads Core's members'
# manifests. --locked: the image builds the resolution SRC/Cargo.lock names —
# the one `cargo test --locked` passed — or fails saying so (audit #3).

# ---------- build ----------
FROM rust:1.94-slim-bookworm AS build

WORKDIR /src

# Not under a colon: cargo prepends <target-dir>/*/deps to LD_LIBRARY_PATH, where
# `:` is the separator (see the note in NODE.BareMetal's Dockerfile).
ENV CARGO_TARGET_DIR=/src/target

# The manifest, the lock, build.rs, tiers.json and src/ — the whole of SRC/.
# build.rs looks for the OS shell and contracts/schemas only for the tests;
# neither is here, and a release build reads neither.
COPY . ./

RUN cargo build --release --locked \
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
