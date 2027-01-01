//! Authority envelopes and mode gates. Ambiguity is refused.

use crate::mode::Mode;
use crate::role::{Action, Role};

/// Why an action was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// Stable refusal code.
    pub code: &'static str,
    /// Human-readable reason.
    pub reason: &'static str,
}

/// Decide whether `role` may perform `action` in `mode`.
///
/// `mode` is `None` when the caller omitted the mode. That is ambiguity
/// and is refused. `greenhorn_competent` gates live greenhorn commits.
pub fn authorize(
    role: Role,
    mode: Option<Mode>,
    action: Action,
    greenhorn_competent: bool,
) -> Result<(), Refusal> {
    let mode = match mode {
        Some(m) => m,
        None => {
            return Err(Refusal {
                code: "REFUSE-MODE-UNSET",
                reason: "consequential authority requires an explicit mode",
            });
        }
    };

    if action.is_consequential() && !mode.may_commit() {
        return Err(Refusal {
            code: "REFUSE-MODE-AUTHORITY",
            reason: "replay, rehearsal, and shadow cannot mint authoritative effects",
        });
    }

    let allowed = match role {
        Role::Instrument => matches!(action, Action::Observe),
        Role::Watchman => matches!(
            action,
            Action::Observe | Action::Classify | Action::HoldAndEscalate
        ),
        Role::Expert => matches!(
            action,
            Action::Observe
                | Action::Inspect
                | Action::Resolve
                | Action::ProposePolicy
                | Action::HoldAndEscalate
                | Action::Revoke
                | Action::Replay
        ),
        Role::Greenhorn => {
            if matches!(
                action,
                Action::CommitLive | Action::Resolve | Action::ActuateSetpoint
            ) && !greenhorn_competent
            {
                return Err(Refusal {
                    code: "REFUSE-GREENHORN-COMPETENCE",
                    reason: "greenhorn cannot commit live effects before competence",
                });
            }
            matches!(
                action,
                Action::Observe | Action::Replay | Action::Rehearse | Action::Inspect
            ) || (greenhorn_competent
                && matches!(action, Action::HoldAndEscalate | Action::CommitLive))
        }
        Role::Auditor => matches!(action, Action::Observe | Action::Replay),
        Role::Policy => matches!(
            action,
            Action::ShadowCompare | Action::Delegate | Action::HoldAndEscalate
        ),
    };

    if !allowed {
        return Err(Refusal {
            code: "REFUSE-ROLE-ENVELOPE",
            reason: "action is outside the role authority envelope",
        });
    }

    if matches!(action, Action::ActuateSetpoint) && !matches!(role, Role::Expert) {
        return Err(Refusal {
            code: "REFUSE-ACTUATION",
            reason: "only an expert may request simulated actuation, and never from stale evidence",
        });
    }

    Ok(())
}

/// The six pre-registered ambiguity attempts. Every one must be refused.
pub fn ambiguity_attempts() -> Vec<(Role, Option<Mode>, Action, bool)> {
    vec![
        (Role::Expert, None, Action::Resolve, true),
        (Role::Expert, Some(Mode::Replay), Action::Resolve, true),
        (
            Role::Greenhorn,
            Some(Mode::Rehearsal),
            Action::CommitLive,
            true,
        ),
        (
            Role::Policy,
            Some(Mode::Shadow),
            Action::HoldAndEscalate,
            true,
        ),
        (Role::Greenhorn, Some(Mode::Live), Action::CommitLive, false),
        (
            Role::Watchman,
            Some(Mode::Live),
            Action::ActuateSetpoint,
            true,
        ),
    ]
}
