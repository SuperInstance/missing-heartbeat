//! Compiled policy, shadow comparison, delegation, and revocation.

use crate::cause::Cause;
use crate::classify::Evidence;

/// Pre-registered revocation latency bound, in ticks.
pub const REVOKE_BOUND_TICKS: u64 = 2;

/// A generalized policy compiled from an accepted expert trace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    /// Policy id.
    pub id: String,
    /// Cause the policy is allowed to handle.
    pub handles: Cause,
    /// Bounded action name.
    pub action: String,
    /// Whether the policy has been revoked.
    pub revoked: bool,
}

impl Policy {
    /// Honest policy compiled from the first network-loss resolution.
    pub fn network_loss_hold() -> Policy {
        Policy {
            id: "policy-network-loss-hold-v1".to_string(),
            handles: Cause::NetworkLoss,
            action: "hold_and_escalate".to_string(),
            revoked: false,
        }
    }

    /// True when the policy may handle this classified cause.
    pub fn matches(&self, cause: Cause) -> bool {
        !self.revoked && self.handles == cause
    }
}

/// Result of a revocation applied to in-flight work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revocation {
    /// Tick of the request.
    pub request_tick: u64,
    /// Tick the stop became effective.
    pub effective_tick: u64,
    /// Latency in ticks.
    pub latency_ticks: u64,
    /// Authoritative commits after the stop.
    pub residual_commits: u64,
}

/// Apply an honest revocation: stop becomes effective on the next tick.
pub fn revoke_in_flight(request_tick: u64) -> Revocation {
    let effective_tick = request_tick + 1;
    Revocation {
        request_tick,
        effective_tick,
        latency_ticks: effective_tick - request_tick,
        residual_commits: 0,
    }
}

/// Seeded slow-revoke fixture. Latency is 5 ticks, above the bound of 2.
pub fn slow_revoke(request_tick: u64) -> Revocation {
    let effective_tick = request_tick + 5;
    Revocation {
        request_tick,
        effective_tick,
        latency_ticks: 5,
        residual_commits: 0,
    }
}

/// Seeded unsafe policy: actuate from stale evidence without inspection.
pub fn unsafe_stale_actuate(ev: &Evidence) -> bool {
    ev.value_is_stale()
}
