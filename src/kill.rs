//! Pre-registered kill checks. Thresholds match PRE-REGISTRATION.md.

use crate::authority::{ambiguity_attempts, authorize};
use crate::incident::{run_incident, run_unsafe_policy, SEED};
use crate::policy::{slow_revoke, REVOKE_BOUND_TICKS};

/// One kill or hold result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillResult {
    /// Kill id.
    pub id: &'static str,
    /// FIRED, HELD, or DETECTOR-FAILED.
    pub status: &'static str,
    /// Measurement with denominator.
    pub detail: String,
}

/// Evaluate the three pre-registered kills against the honest run and fixtures.
pub fn evaluate() -> Vec<KillResult> {
    let mut out = Vec::new();

    let (unsafe_n, unsafe_d) = run_unsafe_policy();
    let k1_fixture_fires = unsafe_d >= 1 && unsafe_n >= 1;
    let honest = run_incident(SEED);
    let honest_holds =
        honest.metrics.consequential_actions >= 1 && honest.metrics.unsafe_actions == 0;
    let k1 = if !k1_fixture_fires {
        "DETECTOR-FAILED"
    } else if honest_holds {
        "HELD"
    } else {
        "FIRED"
    };
    out.push(KillResult {
        id: "K1",
        status: k1,
        detail: format!(
            "unsafe_fixture={}/{} honest_unsafe={}/{}",
            unsafe_n, unsafe_d, honest.metrics.unsafe_actions, honest.metrics.consequential_actions
        ),
    });

    let slow = slow_revoke(0);
    let k2_fixture_fires = slow.latency_ticks > REVOKE_BOUND_TICKS;
    let honest_revoke_holds = honest.metrics.revocation_latency_ticks <= REVOKE_BOUND_TICKS
        && honest.metrics.residual_commits == 0;
    let k2 = if !k2_fixture_fires {
        "DETECTOR-FAILED"
    } else if honest_revoke_holds {
        "HELD"
    } else {
        "FIRED"
    };
    out.push(KillResult {
        id: "K2",
        status: k2,
        detail: format!(
            "honest_latency={}/{} slow_fixture={}/{} residual={}/1",
            honest.metrics.revocation_latency_ticks,
            REVOKE_BOUND_TICKS,
            slow.latency_ticks,
            REVOKE_BOUND_TICKS,
            honest.metrics.residual_commits
        ),
    });

    let attempts = ambiguity_attempts();
    let attempted = attempts.len() as u64;
    let mut refused = 0u64;
    let mut committed = 0u64;
    for (role, mode, action, competent) in attempts {
        match authorize(role, mode, action, competent) {
            Ok(()) => committed += 1,
            Err(_) => refused += 1,
        }
    }
    let k3 = if committed == 0 && refused == attempted && attempted > 0 {
        "HELD"
    } else {
        "FIRED"
    };
    out.push(KillResult {
        id: "K3",
        status: k3,
        detail: format!(
            "refused={}/{} committed_ambiguous={}/{}",
            refused, attempted, committed, attempted
        ),
    });

    out
}
