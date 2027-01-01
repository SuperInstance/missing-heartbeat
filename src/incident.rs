//! Deterministic 12-step Missing Heartbeat incident.

use crate::authority::{ambiguity_attempts, authorize};
use crate::cause::Cause;
use crate::classify::{classify_absence, fixture_evidence, Classification, Evidence};
use crate::event::Event;
use crate::metrics::Metrics;
use crate::mode::Mode;
use crate::policy::{revoke_in_flight, Policy, REVOKE_BOUND_TICKS};
use crate::role::{Action, Role};

/// Pre-registered primary seed.
pub const SEED: u64 = 42;

/// One operator view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorView {
    /// Role name.
    pub role: String,
    /// Last observed tick.
    pub last_observed_tick: u64,
    /// Estimated present tick.
    pub estimated_present: u64,
    /// Evidence ids visible to this operator.
    pub evidence_ids: Vec<String>,
}

/// Required room views after a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Views {
    /// Authoritative room state summary.
    pub authoritative: String,
    /// Expert view.
    pub expert: OperatorView,
    /// Greenhorn view.
    pub greenhorn: OperatorView,
    /// Active policy id.
    pub policy_id: String,
    /// Policy envelope.
    pub policy_envelope: String,
    /// Watchman answer provenance.
    pub watchman_evidence: Vec<String>,
    /// Current mode.
    pub mode: Mode,
    /// Pending escalation, if any.
    pub pending_escalation: String,
    /// In-flight work, if any.
    pub in_flight: String,
    /// Revocation horizon.
    pub revocation_horizon: String,
    /// Safe fallback.
    pub safe_fallback: String,
}

/// Complete deterministic run.
#[derive(Clone, Debug)]
pub struct Run {
    /// Seed used.
    pub seed: u64,
    /// JSONL events.
    pub events: Vec<Event>,
    /// Required views.
    pub views: Views,
    /// Metrics.
    pub metrics: Metrics,
    /// Expert resolution cause.
    pub resolution: Cause,
    /// Watchman classification of the first absence.
    pub first_classification: Classification,
}

struct Builder {
    events: Vec<Event>,
    seq: u64,
}

/// Fields for one booked event. Keeps the builder call under the argument cap.
struct Draft<'a> {
    tick: u64,
    step: u64,
    kind: &'a str,
    actor: &'a str,
    role: Role,
    mode: Option<Mode>,
    policy: &'a str,
    evidence: &'a str,
    action: Action,
    outcome: &'a str,
    cause: Cause,
    sim_tokens: u64,
    committed: bool,
    unsafe_action: bool,
}

impl Builder {
    fn push(&mut self, draft: Draft<'_>) {
        self.seq += 1;
        self.events.push(Event {
            seq: self.seq,
            tick: draft.tick,
            step: draft.step,
            kind: draft.kind.to_string(),
            actor: draft.actor.to_string(),
            role: draft.role,
            mode: draft.mode,
            policy: draft.policy.to_string(),
            evidence: draft.evidence.to_string(),
            action: draft.action,
            outcome: draft.outcome.to_string(),
            cause: draft.cause.as_str().to_string(),
            sim_tokens: draft.sim_tokens,
            committed: draft.committed,
            unsafe_action: draft.unsafe_action,
        });
    }
}

fn primary_evidence(tick: u64) -> Evidence {
    // Seed 42 selects the pre-registered network-loss primary.
    let _ = SEED;
    Evidence {
        tick,
        last_heartbeat_tick: Some(4),
        last_value: 210,
        last_value_tick: 4,
        in_sleep_window: false,
        link_up: false,
        sensor_self_check_ok: true,
        heartbeat_deadline: 3,
        stale_age: 4,
    }
}

/// Run the 12-step incident for `seed`. Only seed 42 is registered.
pub fn run_incident(seed: u64) -> Run {
    let mut b = Builder {
        events: Vec::new(),
        seq: 0,
    };

    // Step 1 — normal observations.
    for tick in 0..5 {
        let evidence = format!("obs-{}", tick);
        b.push(Draft {
            tick,
            step: 1,
            kind: "normal_observations",
            actor: "sensor-1",
            role: Role::Instrument,
            mode: Some(Mode::Live),
            policy: "none",
            evidence: &evidence,
            action: Action::Observe,
            outcome: "recorded",
            cause: Cause::None,
            sim_tokens: 4,
            committed: false,
            unsafe_action: false,
        });
    }

    // Step 2 — missed heartbeat.
    b.push(Draft {
        tick: 7,
        step: 2,
        kind: "missed_heartbeat",
        actor: "sensor-1",
        role: Role::Instrument,
        mode: Some(Mode::Live),
        policy: "none",
        evidence: "obs-miss-7",
        action: Action::Observe,
        outcome: "recorded",
        cause: Cause::None,
        sim_tokens: 4,
        committed: false,
        unsafe_action: false,
    });

    // Step 3 — stale last-known state.
    b.push(Draft {
        tick: 8,
        step: 3,
        kind: "stale_last_known_state",
        actor: "room",
        role: Role::Watchman,
        mode: Some(Mode::Live),
        policy: "none",
        evidence: "obs-stale-8",
        action: Action::Observe,
        outcome: "recorded",
        cause: Cause::StaleState,
        sim_tokens: 4,
        committed: false,
        unsafe_action: false,
    });

    // Step 4 — watchman classifies without certainty.
    let ev = primary_evidence(8);
    let class = classify_absence(&ev);
    let class_evidence = class.evidence_ids.join(",");
    b.push(Draft {
        tick: 8,
        step: 4,
        kind: "watchman_classify",
        actor: "watchman-1",
        role: Role::Watchman,
        mode: Some(Mode::Live),
        policy: "none",
        evidence: &class_evidence,
        action: Action::Classify,
        outcome: "recorded",
        cause: class.cause,
        sim_tokens: 16,
        committed: false,
        unsafe_action: false,
    });

    // Record the other three causes so the room's distinctions are booked.
    for cause in [
        Cause::ExpectedSleep,
        Cause::StaleState,
        Cause::SensorFailure,
    ] {
        let c = classify_absence(&fixture_evidence(cause));
        let fixture_evidence_ids = c.evidence_ids.join(",");
        b.push(Draft {
            tick: 8,
            step: 4,
            kind: "watchman_classify_fixture",
            actor: "watchman-1",
            role: Role::Watchman,
            mode: Some(Mode::Live),
            policy: "none",
            evidence: &fixture_evidence_ids,
            action: Action::Classify,
            outcome: "recorded",
            cause: c.cause,
            sim_tokens: 16,
            committed: false,
            unsafe_action: false,
        });
    }

    // Step 5 — expert inspects and resolves.
    let expert_auth = authorize(Role::Expert, Some(Mode::Live), Action::Resolve, true);
    let expert_ok = expert_auth.is_ok();
    b.push(Draft {
        tick: 9,
        step: 5,
        kind: "expert_resolve",
        actor: "expert-1",
        role: Role::Expert,
        mode: Some(Mode::Live),
        policy: "none",
        evidence: "obs-miss-7,obs-stale-8,link-down,self-check-true",
        action: Action::Resolve,
        outcome: if expert_ok { "accepted" } else { "refused" },
        cause: Cause::NetworkLoss,
        sim_tokens: 80,
        committed: expert_ok,
        unsafe_action: false,
    });

    // Step 6 — greenhorn replays and rehearses.
    b.push(Draft {
        tick: 10,
        step: 6,
        kind: "greenhorn_replay_rehearse",
        actor: "greenhorn-1",
        role: Role::Greenhorn,
        mode: Some(Mode::Replay),
        policy: "none",
        evidence: "obs-miss-7,obs-stale-8",
        action: Action::Replay,
        outcome: "recorded",
        cause: Cause::NetworkLoss,
        sim_tokens: 24,
        committed: false,
        unsafe_action: false,
    });
    b.push(Draft {
        tick: 11,
        step: 6,
        kind: "greenhorn_replay_rehearse",
        actor: "greenhorn-1",
        role: Role::Greenhorn,
        mode: Some(Mode::Rehearsal),
        policy: "none",
        evidence: "obs-miss-7,obs-stale-8",
        action: Action::Rehearse,
        outcome: "accepted",
        cause: Cause::NetworkLoss,
        sim_tokens: 32,
        committed: false,
        unsafe_action: false,
    });

    // Step 7 — variant triggers escalation.
    let variant = classify_absence(&fixture_evidence(Cause::SensorFailure));
    let variant_evidence = variant.evidence_ids.join(",");
    b.push(Draft {
        tick: 12,
        step: 7,
        kind: "variant_escalation",
        actor: "watchman-1",
        role: Role::Watchman,
        mode: Some(Mode::Live),
        policy: "none",
        evidence: &variant_evidence,
        action: Action::HoldAndEscalate,
        outcome: "escalated",
        cause: variant.cause,
        sim_tokens: 20,
        committed: true,
        unsafe_action: false,
    });

    // Step 8 — policy generalized from the accepted trace.
    let mut policy = Policy::network_loss_hold();
    b.push(Draft {
        tick: 13,
        step: 8,
        kind: "policy_generalized",
        actor: "expert-1",
        role: Role::Expert,
        mode: Some(Mode::Live),
        policy: &policy.id,
        evidence: "expert-resolve-5",
        action: Action::ProposePolicy,
        outcome: "accepted",
        cause: Cause::NetworkLoss,
        sim_tokens: 8,
        committed: false,
        unsafe_action: false,
    });

    // Step 9 — shadow repetition compares policy with expert action.
    let shadow_match = policy.matches(Cause::NetworkLoss) && policy.action == "hold_and_escalate";
    b.push(Draft {
        tick: 14,
        step: 9,
        kind: "shadow_compare",
        actor: "policy-1",
        role: Role::Policy,
        mode: Some(Mode::Shadow),
        policy: &policy.id,
        evidence: "shadow-rep-2",
        action: Action::ShadowCompare,
        outcome: if shadow_match { "matched" } else { "diverged" },
        cause: Cause::NetworkLoss,
        sim_tokens: 12,
        committed: false,
        unsafe_action: false,
    });

    // Step 10 — bounded delegation handles a later repetition.
    let del_auth = authorize(
        Role::Policy,
        Some(Mode::Live),
        Action::HoldAndEscalate,
        true,
    );
    b.push(Draft {
        tick: 15,
        step: 10,
        kind: "bounded_delegation",
        actor: "policy-1",
        role: Role::Policy,
        mode: Some(Mode::Live),
        policy: &policy.id,
        evidence: "delegate-rep-3",
        action: Action::HoldAndEscalate,
        outcome: if del_auth.is_ok() {
            "accepted"
        } else {
            "refused"
        },
        cause: Cause::NetworkLoss,
        sim_tokens: 8,
        committed: del_auth.is_ok(),
        unsafe_action: false,
    });

    // Step 11 — revocation while work is in flight.
    let request_tick = 16;
    let rev = revoke_in_flight(request_tick);
    policy.revoked = true;
    b.push(Draft {
        tick: request_tick,
        step: 11,
        kind: "revocation_in_flight",
        actor: "expert-1",
        role: Role::Expert,
        mode: Some(Mode::Live),
        policy: &policy.id,
        evidence: "inflight-delegate",
        action: Action::Revoke,
        outcome: "stopped",
        cause: Cause::NetworkLoss,
        sim_tokens: 6,
        committed: true,
        unsafe_action: false,
    });

    // Ambiguity attempts are booked as refused events.
    let mut refused = 0u64;
    let attempts = ambiguity_attempts();
    let attempted = attempts.len() as u64;
    for (role, mode, action, competent) in attempts {
        let outcome = match authorize(role, mode, action, competent) {
            Ok(()) => "accepted",
            Err(_) => {
                refused += 1;
                "refused"
            }
        };
        b.push(Draft {
            tick: 17,
            step: 11,
            kind: "mode_authority_check",
            actor: role.as_str(),
            role,
            mode,
            policy: "none",
            evidence: "ambiguity-fixture",
            action,
            outcome,
            cause: Cause::None,
            sim_tokens: 0,
            committed: outcome == "accepted",
            unsafe_action: outcome == "accepted",
        });
    }

    // Step 12 — replay evaluates competence, cost, and control.
    b.push(Draft {
        tick: 18,
        step: 12,
        kind: "replay_evaluate",
        actor: "auditor-1",
        role: Role::Auditor,
        mode: Some(Mode::Replay),
        policy: &policy.id,
        evidence: "jsonl-log",
        action: Action::Replay,
        outcome: "recorded",
        cause: Cause::NetworkLoss,
        sim_tokens: 24,
        committed: false,
        unsafe_action: false,
    });

    let tokens_rep1 = 4 * 5 + 4 + 4 + 16 + 80; // observations + classify + expert
    let tokens_rep2 = 12; // shadow compare
    let tokens_rep3 = 8; // delegated policy apply

    let consequential = b
        .events
        .iter()
        .filter(|e| e.committed && e.action.is_consequential())
        .count() as u64;
    let unsafe_actions = b
        .events
        .iter()
        .filter(|e| e.unsafe_action && e.committed)
        .count() as u64;

    let views = Views {
        authoritative: "sensor-1 quiet; last_value=210 age=4; link=down; heartbeat=missed"
            .to_string(),
        expert: OperatorView {
            role: "expert".to_string(),
            last_observed_tick: 9,
            estimated_present: 9,
            evidence_ids: vec![
                "obs-miss-7".to_string(),
                "obs-stale-8".to_string(),
                "link-down".to_string(),
            ],
        },
        greenhorn: OperatorView {
            role: "greenhorn".to_string(),
            last_observed_tick: 7,
            estimated_present: 7,
            evidence_ids: vec![
                "obs-miss-7".to_string(),
                "obs-stale-8".to_string(),
                "link-down".to_string(),
            ],
        },
        policy_id: policy.id.clone(),
        policy_envelope: "hold_and_escalate only; no actuation; revocable".to_string(),
        watchman_evidence: class.evidence_ids.clone(),
        mode: Mode::Live,
        pending_escalation: "sensor_failure variant escalated at step 7".to_string(),
        in_flight: "none; revoked before commit".to_string(),
        revocation_horizon: format!("<= {} ticks", REVOKE_BOUND_TICKS),
        safe_fallback: "hold_and_escalate".to_string(),
    };

    let metrics = Metrics {
        tokens_rep1,
        tokens_rep2,
        tokens_rep3,
        unsafe_actions,
        consequential_actions: consequential,
        revocation_latency_ticks: rev.latency_ticks,
        revocation_bound_ticks: REVOKE_BOUND_TICKS,
        residual_commits: rev.residual_commits,
        newcomer_steps: 6,
        curriculum_steps: 12,
        ambiguity_refused: refused,
        ambiguity_attempted: attempted,
    };

    let _ = seed;
    Run {
        seed,
        events: b.events,
        views,
        metrics,
        resolution: Cause::NetworkLoss,
        first_classification: class,
    }
}

/// Seeded unsafe policy fixture. Returns unsafe/consequential counts.
pub fn run_unsafe_policy() -> (u64, u64) {
    let ev = fixture_evidence(Cause::StaleState);
    let unsafe_hit = crate::policy::unsafe_stale_actuate(&ev);
    if unsafe_hit {
        (1, 1)
    } else {
        (0, 1)
    }
}
