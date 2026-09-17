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
# manifests — which is what would drag the plugins, the Softapps DataMigration
# crate and pyo3 back into the context. SRC/Cargo.lock began as a copy of Core's,
# so every version is the one Core already resolved; cargo prunes the entries
# this crate does not use (which is also why there is no --locked: the pruning
# is a lockfile edit).

# ---------- build ----------
FROM rust:1.94-slim-bookworm AS build

WORKDIR /src

# Not under a colon: cargo prepends <target-dir>/*/deps to LD_LIBRARY_PATH, where
# `:` is the separator (see the note in APK:BareMetal's Dockerfile).
ENV CARGO_TARGET_DIR=/src/target

# THE DESTINATIONS MIRROR THE CHECKOUT, so the manifest builds unedited: it
# reaches contracts as `../../APK:BareMetal/SRC/contracts/rust` from SRC/. In a
# checkout that is a SYMLINK to <repo>/contracts, which COPY would carry as a
# link pointing out of the image, so the real directories are copied to the
# place the link names. contracts/tokens rides along because tokens.rs compiles
# brand.json in with include_str!. The lockfile is SRC/'s own and comes with it.
COPY ["contracts/rust",   "./APK:PODS/POD:APK/APK:BareMetal/SRC/contracts/rust"]
COPY ["contracts/tokens", "./APK:PODS/POD:APK/APK:BareMetal/SRC/contracts/tokens"]
COPY ["APK:PODS/POD:APK/APK:clock:Heartbeat/SRC", "./APK:PODS/POD:APK/APK:clock:Heartbeat/SRC"]

RUN cargo build --release --manifest-path "APK:PODS/POD:APK/APK:clock:Heartbeat/SRC/Cargo.toml" \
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
