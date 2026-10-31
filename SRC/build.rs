// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! Finds `contracts/schemas/AgentHeartbeat.schema.json` for the `agent_roster`
//! tests (`APK_CONTRACTS_DIR` first, then a `contracts/` up from the manifest)
//! and hands its path over as `APK_AGENT_SCHEMA` with `cfg(contracts_schema)`.
//! The SDK tag ships no schema files, so a standalone clone runs the guard
//! test instead. (It also found the OS shell's tier table for the retired
//! `tier_parity` test; the shell now reads `<root>/Tiers`.) A release build
//! reads none of this.

use std::env;
use std::path::PathBuf;

/// The roster contract the `agent_roster` tests check the beat against. The SDK
/// tag this crate builds from ships the Rust crate, not the schema files, so
/// the schema is found the same way as the shell's table: `APK_CONTRACTS_DIR`
/// first, then a `contracts/` up from the manifest (the monorepo root).
const AGENT_SCHEMA: &str = "schemas/AgentHeartbeat.schema.json";

fn main() {
    println!("cargo::rustc-check-cfg=cfg(contracts_schema)");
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

}
