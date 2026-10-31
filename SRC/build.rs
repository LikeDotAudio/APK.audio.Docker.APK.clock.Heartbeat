// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! Finds the shell's copy of the tier table for the `tier_parity` test.
//!
//! The test compares `TIERS` with `OS.HEARTBEAT_TIERS` in
//! `PODS/POD.THIN/OS/Midi/heartbeat/heartbeat-clock.js`, a different repo. It
//! used to `include_str!` that path unconditionally, so `cargo test` failed to
//! COMPILE anywhere the OS tree is not beside this crate — the image's build
//! context, a standalone clone. Now this script looks for it (`APK_OS_DIR`
//! first, then up from the manifest), and only when it is found does the test
//! module get `cfg(shell_clock)` and the file's path in `APK_SHELL_CLOCK`.
//!
//! Not found is not silent: the test module then compiles a guard test that
//! FAILS when it can see a `POD.THIN` beside it — the checkout, where the file
//! should be — so a moved tree is a red test, not a skipped comparison
//! (PLAN-302.01 was a comparison that quietly stopped comparing). A release
//! build never reads any of this.

use std::env;
use std::path::PathBuf;

const SHELL_CLOCK: &str = "Midi/heartbeat/heartbeat-clock.js";
/// The roster contract the `agent_roster` tests check the beat against. The SDK
/// tag this crate builds from ships the Rust crate, not the schema files, so
/// the schema is found the same way as the shell's table: `APK_CONTRACTS_DIR`
/// first, then a `contracts/` up from the manifest (the monorepo root).
const AGENT_SCHEMA: &str = "schemas/AgentHeartbeat.schema.json";

fn main() {
    println!("cargo::rustc-check-cfg=cfg(shell_clock)");
    println!("cargo::rustc-check-cfg=cfg(contracts_schema)");
    println!("cargo::rerun-if-env-changed=APK_OS_DIR");
    println!("cargo::rerun-if-env-changed=APK_CONTRACTS_DIR");
    println!("cargo::rerun-if-changed=build.rs");

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));

    let mut schemas: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = env::var("APK_CONTRACTS_DIR") {
        if !dir.trim().is_empty() {
            schemas.push(PathBuf::from(dir.trim()).join(AGENT_SCHEMA));
        }
    }
    for up in manifest.ancestors() {
        schemas.push(up.join("contracts").join(AGENT_SCHEMA));
    }
    if let Some(found) = schemas.iter().find(|p| p.is_file()) {
        println!("cargo::rerun-if-changed={}", found.display());
        println!("cargo::rustc-cfg=contracts_schema");
        println!("cargo::rustc-env=APK_AGENT_SCHEMA={}", found.display());
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = env::var("APK_OS_DIR") {
        if !dir.trim().is_empty() {
            candidates.push(PathBuf::from(dir.trim()).join(SHELL_CLOCK));
        }
    }
    for up in manifest.ancestors() {
        candidates.push(up.join("POD.THIN").join("OS").join(SHELL_CLOCK));
    }

    if let Some(found) = candidates.iter().find(|p| p.is_file()) {
        println!("cargo::rerun-if-changed={}", found.display());
        println!("cargo::rustc-cfg=shell_clock");
        println!("cargo::rustc-env=APK_SHELL_CLOCK={}", found.display());
    } else {
        // Re-run when the tree appears, so a later checkout picks it up.
        for up in manifest.ancestors() {
            let pod = up.join("POD.THIN");
            if pod.is_dir() {
                println!("cargo::rerun-if-changed={}", pod.display());
            }
        }
    }
}
