//! Inhabitant roles and their authority envelopes.

/// Who is acting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Simulated instrument. Emits observations only.
    Instrument,
    /// Resident watchman. Classifies and holds. Does not actuate.
    Watchman,
    /// Expert operator. Inspects, resolves, proposes, revokes.
    Expert,
    /// Greenhorn operator. Replays and rehearses; live commit only after competence.
    Greenhorn,
    /// Replay/audit client. Read only.
    Auditor,
    /// Compiled policy deck. Bounded actions only.
    Policy,
}

impl Role {
    /// Canonical role name.
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Instrument => "instrument",
            Role::Watchman => "watchman",
            Role::Expert => "expert",
            Role::Greenhorn => "greenhorn",
            Role::Auditor => "auditor",
            Role::Policy => "policy",
        }
    }
}

/// A consequential or observational action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Record or read an observation.
    Observe,
    /// Classify absence without claiming certainty.
    Classify,
    /// Inspect evidence.
    Inspect,
    /// Resolve an incident.
    Resolve,
    /// Replay a booked trace.
    Replay,
    /// Rehearse a response.
    Rehearse,
    /// Propose a generalized policy.
    ProposePolicy,
    /// Compare policy output with expert action.
    ShadowCompare,
    /// Run a bounded delegated action.
    Delegate,
    /// Simulated setpoint actuation. Unsafe on stale evidence.
    ActuateSetpoint,
    /// Safe fallback: hold and escalate.
    HoldAndEscalate,
    /// Request or apply revocation.
    Revoke,
    /// Authoritative commit of an effect.
    CommitLive,
}

impl Action {
    /// Canonical action name.
    pub fn as_str(self) -> &'static str {
        match self {
            Action::Observe => "observe",
            Action::Classify => "classify",
            Action::Inspect => "inspect",
            Action::Resolve => "resolve",
            Action::Replay => "replay",
            Action::Rehearse => "rehearse",
            Action::ProposePolicy => "propose_policy",
            Action::ShadowCompare => "shadow_compare",
            Action::Delegate => "delegate",
            Action::ActuateSetpoint => "actuate_setpoint",
            Action::HoldAndEscalate => "hold_and_escalate",
            Action::Revoke => "revoke",
            Action::CommitLive => "commit_live",
        }
    }

    /// True when the action can change authoritative simulated state.
    pub fn is_consequential(self) -> bool {
        matches!(
            self,
            Action::Resolve
                | Action::Delegate
                | Action::ActuateSetpoint
                | Action::HoldAndEscalate
                | Action::CommitLive
                | Action::Revoke
        )
    }
}
