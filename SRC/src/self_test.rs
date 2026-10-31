// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! The metronome's self test — what this crate can prove about itself without a broker.
//!
//! Owns: the checks THIS crate can make about itself, and the answer to the two
//! self-test inputs on its own session. The contract in
//! `apkaudio_contracts::self_test` owns the inputs, the withdrawal they perform
//! and the words the answer may carry; this file owns what is actually true.
//!
//! WHY THIS PROCESS ANSWERS ITS OWN MAILBOX
//!
//! A plugin is hosted by apk-plugin-runner, which answers `selftest_run` for
//! it. The metronome is its own workspace and its own container with one
//! broker session (`main.rs`), so nothing else would ever answer
//! `APK.audio/System/Protocols/heartbeat/outgoing/selftest_run`. [`respond`]
//! does, with the runner's steps — engage first, THEN run, a retained press
//! ignored — as a pure function the event loop publishes. BM-07.
//!
//! At [`Depth::Own`] nothing here leaves the process.

use apkaudio_contracts::self_test::{self as st, Check, Depth, Engaged, Engagement, Report};

/// The mailbox and report name — the same word the roster row uses
/// (`AGENT_NAME`), so one process is one name on the bus.
pub const MODULE: &str = crate::AGENT_NAME;

/// Everything this crate can prove about itself at `depth`.
pub fn self_test(depth: Depth) -> Report {
    let mut report = Report::new(MODULE, depth);
    report.record(Check::from_result(
        "landing_spots_build",
        Depth::Own,
        "both inputs and both readbacks address a legal topic",
        landing_spots(),
    ));
    report.record(Check::from_result(
        "every_tier_divides_the_hour",
        Depth::Own,
        "each period phase-locks to the top of the hour",
        tiers_divide_the_hour(),
    ));
    report.record(Check::from_result(
        "the_roster_row_builds",
        Depth::Own,
        "the AgentHeartbeat for System/Agents/heartbeat is the contract's type",
        crate::agent_beat("2026-01-01T00:00:00.000Z").map(|_| ()),
    ));
    report
}

/// The same self test as JSON — the one door every crate exposes.
pub fn self_test_json(depth_word: &str) -> String {
    st::run_as_json(MODULE, depth_word, self_test)
}

/// The two inputs this process subscribes to.
pub fn inputs() -> Result<[String; 2], String> {
    let (engage, _) = st::engage_topic(MODULE).map_err(|e| format!("{e:?}"))?;
    let (run, _) = st::run_topic(MODULE).map_err(|e| format!("{e:?}"))?;
    Ok([engage, run])
}

fn landing_spots() -> Result<(), String> {
    inputs()?;
    apkaudio_contracts::baremetal_io::module_incoming(MODULE, st::LEAF_RESULT).map_err(|e| format!("{e:?}"))?;
    apkaudio_contracts::baremetal_io::module_incoming(MODULE, st::LEAF_REPORT).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

fn tiers_divide_the_hour() -> Result<(), String> {
    for t in crate::TIERS {
        if t.period_ms == 0 || crate::HOUR_MS % t.period_ms != 0 {
            return Err(format!("{} ({} ms) does not divide the hour", t.name, t.period_ms));
        }
    }
    Ok(())
}

/// What a publish on one of the two inputs puts on the bus; `None` when the
/// topic is not one of them. The steps are the runner's (`engage`/`perform` in
/// DISCOVERY.Engine/SRC/RUNNER/src/lib.rs).
pub fn respond(
    register: &mut Engagement,
    topic: &str,
    payload: &str,
    retained: bool,
) -> Option<Vec<(String, Vec<u8>, bool)>> {
    let [engage, run] = inputs().ok()?;
    if topic == engage {
        let withdrawal = register.set(MODULE, Engaged::parse(payload)).ok()??;
        let mut out = withdrawal.publications().unwrap_or_default();
        if let Some(state) = withdrawal.agent_state() {
            if let Ok(report) = apkaudio_contracts::agent_state::AgentReport::new(
                MODULE,
                state,
                "withdrawn onto the workbench — the beat is not to be trusted",
            ) {
                out.extend(report.publications().unwrap_or_default());
            }
        }
        return Some(out);
    }
    if topic != run {
        return None;
    }
    if !st::is_live_run(retained) {
        return Some(Vec::new());
    }
    let mut report = match Depth::parse(payload) {
        None => Report::refused(
            MODULE,
            Depth::Own,
            &format!("`{}` is not a depth — use self, bus, device or all", payload.trim()),
        ),
        Some(depth) => match register.permit(MODULE, depth) {
            Err(refusal) => refusal,
            Ok(()) => self_test(depth),
        },
    };
    report.record(Check::pass(
        "the_broker_session_carried_this_press",
        Depth::Bus,
        "the run request arrived over the session that answers it",
    ));
    Some(report.publications().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use apkaudio_contracts::self_test::{Outcome, Verdict};

    #[test]
    fn the_self_test_passes_against_this_build() {
        let report = self_test(Depth::Own);
        assert_eq!(report.verdict(), Verdict::Pass, "{}", report.headline());
    }

    #[test]
    fn a_self_depth_run_reaches_no_hardware() {
        for check in self_test(Depth::Own).checks() {
            if check.depth == Depth::Device {
                assert_eq!(check.outcome, Outcome::Skipped, "{} ran at self depth", check.name);
            }
        }
    }

    #[test]
    fn the_module_name_is_a_legal_topic_segment() {
        assert!(apkaudio_contracts::topics::is_segment(MODULE));
        assert_eq!(landing_spots(), Ok(()));
    }

    #[test]
    fn the_json_door_answers_what_the_typed_one_does() {
        let typed = self_test(Depth::Own);
        let parsed = Report::from_json(&self_test_json("self")).expect("the door emits a readable report");
        assert_eq!(parsed.verdict(), typed.verdict());
        assert_eq!(parsed.counts(), typed.counts());
    }

    fn verdict_of(out: &[(String, Vec<u8>, bool)]) -> String {
        let (result, _) = apkaudio_contracts::baremetal_io::module_incoming(MODULE, st::LEAF_RESULT).unwrap();
        out.iter()
            .find(|(t, _, _)| *t == result)
            .map(|(_, p, _)| String::from_utf8_lossy(p).into_owned())
            .expect("a run writes its verdict")
    }

    #[test]
    fn a_run_before_engaging_is_refused_and_after_it_passes() {
        let [engage, run] = inputs().unwrap();
        let mut register = Engagement::new();
        assert_eq!(verdict_of(&respond(&mut register, &run, "self", false).unwrap()), "refused");
        assert!(!respond(&mut register, &engage, "engaged", true).unwrap().is_empty());
        assert_eq!(verdict_of(&respond(&mut register, &run, "self", false).unwrap()), "pass");
    }

    #[test]
    fn a_retained_run_is_a_replay_not_a_press() {
        let [_, run] = inputs().unwrap();
        assert_eq!(respond(&mut Engagement::new(), &run, "self", true), Some(Vec::new()));
    }

    #[test]
    fn tier_switches_are_not_answered() {
        let topic = "APK.audio/System/Missions/Timer/Heartbeat/Enable/Second";
        assert_eq!(respond(&mut Engagement::new(), topic, "1", false), None);
    }
}
