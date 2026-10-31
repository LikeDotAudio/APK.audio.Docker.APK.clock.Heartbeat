// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! The tier table and the arithmetic of the hour — no client, no clock read.
//!
//! ONE TABLE, AND IT IS DATA. `SRC/tiers.json` is the only copy: it is
//! compiled in here and published retained at `<root>/Tiers` (see bus.rs), so
//! the shell can take the periods from the daemon that beats them. It was a
//! Rust `const` beside a hand-kept JavaScript twin (`OS.HEARTBEAT_TIERS`); the
//! parity test in main.rs still holds the twin until the shell reads the
//! retained table.
//!
//! Everything below is a pure function of its arguments, so the scheduling and
//! the status document are tested without a broker (audit 2026-10-30 #5).

use std::sync::OnceLock;

use serde_json::{json, Map, Value};

/// Milliseconds in the hour every tier is phase-locked to.
pub const HOUR_MS: u64 = 3_600_000;

/// The table as shipped. `include_str!`, not a run-time read: the binary in the
/// image carries the table it was tested with.
const TIERS_JSON: &str = include_str!("../tiers.json");

/// One rate the metronome can beat at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tier {
    pub name: String,
    /// Must divide [`HOUR_MS`].
    pub period_ms: u64,
    /// Off for the fast tiers: 1 kHz is a thing to opt into.
    pub default_on: bool,
    /// What this tier *is*, published so the switch panel explains itself.
    pub meaning: String,
}

/// Parse a tier table document. Refuses an empty table, a duplicate name, a
/// name that is not one topic level, and a period that does not divide the
/// hour — each would beat, wrongly, rather than fail.
pub fn parse_table(text: &str) -> Result<Vec<Tier>, String> {
    let doc: Value = serde_json::from_str(text).map_err(|e| format!("tiers.json is not JSON: {e}"))?;
    let rows = doc["tiers"].as_array().ok_or("tiers.json has no `tiers` array")?;
    let mut out: Vec<Tier> = Vec::with_capacity(rows.len());
    for row in rows {
        let name = row["name"].as_str().ok_or("a tier has no `name`")?.to_string();
        if name.is_empty() || name.contains(['/', '+', '#']) {
            return Err(format!("tier name {name:?} is not one topic level"));
        }
        if out.iter().any(|t| t.name.eq_ignore_ascii_case(&name)) {
            return Err(format!("tier {name} is declared twice"));
        }
        let period_ms = row["periodMs"].as_u64().ok_or_else(|| format!("tier {name} has no integer `periodMs`"))?;
        if period_ms == 0 || HOUR_MS % period_ms != 0 {
            return Err(format!("tier {name} has period {period_ms} ms, which does not divide the hour ({HOUR_MS} ms)"));
        }
        let default_on = row["defaultOn"].as_bool().ok_or_else(|| format!("tier {name} has no boolean `defaultOn`"))?;
        let meaning = row["meaning"].as_str().unwrap_or_default().to_string();
        out.push(Tier { name, period_ms, default_on, meaning });
    }
    if out.is_empty() {
        return Err("tiers.json declares no tier".into());
    }
    Ok(out)
}

/// The compiled-in table. A malformed `tiers.json` panics on first use, which
/// `cargo test` reaches before any image is built.
pub fn tiers() -> &'static [Tier] {
    static TABLE: OnceLock<Vec<Tier>> = OnceLock::new();
    TABLE.get_or_init(|| parse_table(TIERS_JSON).unwrap_or_else(|e| panic!("{e}")))
}

/// The position of `name` in the table, case-insensitively (a switch topic's
/// last level).
pub fn index_of(table: &[Tier], name: &str) -> Option<usize> {
    table.iter().position(|t| t.name.eq_ignore_ascii_case(name))
}

/// The next edge of a `period_ms` grid strictly after `now_ms`: its absolute
/// deadline, and its edge number within the hour (what a GO carries).
/// Recomputed from the wall clock every time, so an overslept task rejoins the
/// grid instead of dragging every later beat behind it.
pub fn next_edge(now_ms: u64, period_ms: u64) -> (u64, u64) {
    let hour_start = now_ms - (now_ms % HOUR_MS);
    let elapsed = now_ms - hour_start;
    // `+ 1`: a wakeup that lands exactly on an edge must not fire it twice.
    let next_index = (elapsed / period_ms) + 1;
    (hour_start + next_index * period_ms, next_index % (HOUR_MS / period_ms))
}

/// `GO:<edge>:<unix_micros>` — the edge a listener syncs to, and the instant it
/// was stamped (how it measures how late the bus delivered it).
pub fn go_payload(edge: u64, unix_us: u64) -> String {
    format!("GO:{edge}:{unix_us}")
}

/// Milliseconds until the next whole second — the status block's cadence.
pub fn until_next_second(now_ms: u64) -> u64 {
    1000 - (now_ms % 1000)
}

/// The retained table at `<root>/Tiers`: the periods, defaults and meanings, in
/// table order. What the shell should read instead of restating them.
pub fn table_doc(table: &[Tier]) -> Value {
    let rows: Vec<Value> = table
        .iter()
        .map(|t| json!({ "name": t.name, "periodMs": t.period_ms, "perHour": HOUR_MS / t.period_ms,
                          "defaultOn": t.default_on, "meaning": t.meaning }))
        .collect();
    json!({ "version": 1, "hourMs": HOUR_MS, "tiers": rows })
}

/// The retained `<root>/Status` block: where in the hour we are and which tiers
/// actually beat. `live[i]` is `(enabled, ticks)` for `table[i]`.
pub fn status_doc(root: &str, now_ms: u64, table: &[Tier], live: &[(bool, u64)]) -> Value {
    let elapsed = now_ms % HOUR_MS;
    let mut tiers = Map::new();
    for (t, (enabled, ticks)) in table.iter().zip(live) {
        tiers.insert(
            t.name.clone(),
            json!({ "periodMs": t.period_ms, "perHour": HOUR_MS / t.period_ms, "meaning": t.meaning,
                    "enabled": enabled, "ticks": ticks }),
        );
    }
    json!({
        "status": "online",
        "root": root,
        "unixMs": now_ms,
        // Where the hour is, in the units the mission is built on.
        "beat": elapsed / 36_000,
        "sub": (elapsed % 36_000) / 360,
        "second": elapsed / 1000 % 60,
        "minute": elapsed / 60_000,
        "tiers": tiers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_parses_and_every_period_divides_the_hour() {
        let t = tiers();
        assert_eq!(t.len(), 8);
        assert!(t.iter().all(|t| HOUR_MS % t.period_ms == 0));
        // The fast tiers stay opt-in.
        for fast in ["Milli", "Centi", "Frame"] {
            assert!(!t[index_of(t, fast).unwrap()].default_on, "{fast} must default off");
        }
    }

    #[test]
    fn a_bad_table_is_refused_not_beaten() {
        assert!(parse_table(r#"{"tiers":[{"name":"Odd","periodMs":7,"defaultOn":true}]}"#).is_err());
        assert!(parse_table(r#"{"tiers":[{"name":"A/B","periodMs":10,"defaultOn":true}]}"#).is_err());
        assert!(parse_table(r#"{"tiers":[{"name":"X","periodMs":10,"defaultOn":true},{"name":"x","periodMs":10,"defaultOn":true}]}"#).is_err());
        assert!(parse_table(r#"{"tiers":[]}"#).is_err());
        assert!(parse_table("not json").is_err());
    }

    #[test]
    fn the_next_edge_is_strictly_later_and_numbered_in_the_hour() {
        let hour = 10 * HOUR_MS;
        // Exactly on an edge: the NEXT one, not this one again.
        assert_eq!(next_edge(hour + 1000, 1000), (hour + 2000, 2));
        assert_eq!(next_edge(hour + 1001, 1000), (hour + 2000, 2));
        // The last edge of the hour is edge 0 of the next.
        assert_eq!(next_edge(hour + HOUR_MS - 1, 1000), (hour + HOUR_MS, 0));
        assert_eq!(next_edge(hour, HOUR_MS), (hour + HOUR_MS, 0));
        assert_eq!(go_payload(7, 42), "GO:7:42");
        assert_eq!(until_next_second(hour + 250), 750);
    }

    #[test]
    fn the_status_block_says_where_the_hour_is() {
        let t = tiers();
        let live: Vec<(bool, u64)> = t.iter().map(|t| (t.default_on, 3)).collect();
        // 12 minutes, 34.5 seconds into the hour.
        let now = 5 * HOUR_MS + 754_500;
        let doc = status_doc("R", now, t, &live);
        assert_eq!(doc["status"], "online");
        assert_eq!(doc["minute"], 12);
        assert_eq!(doc["second"], 34);
        assert_eq!(doc["beat"], 754_500 / 36_000);
        assert_eq!(doc["tiers"]["Second"]["enabled"], true);
        assert_eq!(doc["tiers"]["Milli"]["enabled"], false);
        assert_eq!(doc["tiers"]["Hour"]["perHour"], 1);
    }

    #[test]
    fn the_retained_table_carries_every_tier_in_order() {
        let doc = table_doc(tiers());
        let names: Vec<&str> = doc["tiers"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Milli", "Centi", "Frame", "Sub", "Second", "Beat", "Minute", "Hour"]);
        assert_eq!(doc["tiers"][2]["periodMs"], 36);
    }
}
