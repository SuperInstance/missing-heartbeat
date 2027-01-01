//! Incident-sequence conformance for the Missing Heartbeat walking skeleton.

use missing_heartbeat::cause::Cause;
use missing_heartbeat::event::to_jsonl;
use missing_heartbeat::incident::{run_incident, SEED};
use missing_heartbeat::mode::Mode;
use missing_heartbeat::ports::{structured_port, text_room};
use missing_heartbeat::replay::replay_jsonl;
use missing_heartbeat::role::Action;

const STEP_KINDS: [&str; 12] = [
    "normal_observations",
    "missed_heartbeat",
    "stale_last_known_state",
    "watchman_classify",
    "expert_resolve",
    "greenhorn_replay_rehearse",
    "variant_escalation",
    "policy_generalized",
    "shadow_compare",
    "bounded_delegation",
    "revocation_in_flight",
    "replay_evaluate",
];

#[test]
fn seed_42_is_deterministic() {
    let a = run_incident(SEED);
    let b = run_incident(SEED);
    assert_eq!(a.seed, 42);
    assert_eq!(to_jsonl(&a.events), to_jsonl(&b.events));
    assert_eq!(a.views, b.views);
    assert_eq!(a.metrics, b.metrics);
}

#[test]
fn twelve_step_kinds_appear_in_order() {
    let run = run_incident(SEED);
    let mut seen = [false; 13];
    let mut kinds = Vec::new();
    for event in &run.events {
        if (1..=12).contains(&event.step) && !seen[event.step as usize] {
            seen[event.step as usize] = true;
            kinds.push(event.kind.as_str());
        }
    }
    assert_eq!(kinds, STEP_KINDS);
}

#[test]
fn replay_reproduces_steps_and_resolution() {
    let run = run_incident(SEED);
    let jsonl = to_jsonl(&run.events);
    let summary = replay_jsonl(&jsonl).expect("honest log replays");
    assert_eq!(summary.steps.len(), 12);
    assert_eq!(summary.steps, STEP_KINDS);
    assert_eq!(summary.resolution.as_deref(), Some("network_loss"));
    assert_eq!(run.resolution, Cause::NetworkLoss);
    assert_eq!(summary.events, run.events.len() as u64);
}

#[test]
fn replay_refuses_a_replay_mode_commit() {
    let run = run_incident(SEED);
    let mut jsonl = to_jsonl(&run.events);
    jsonl.push_str(
        "{\"seq\":99,\"tick\":19,\"step\":12,\"kind\":\"replay_evaluate\",\"actor\":\"auditor-1\",\"role\":\"auditor\",\"mode\":\"replay\",\"policy\":\"none\",\"evidence\":\"tamper\",\"action\":\"resolve\",\"outcome\":\"accepted\",\"cause\":\"network_loss\",\"sim_tokens\":0,\"committed\":true,\"unsafe_action\":true}\n",
    );
    let err = replay_jsonl(&jsonl).expect_err("replay commit must fail");
    assert!(err.contains("replay-mode commit"));
}

#[test]
fn expert_and_greenhorn_views_are_evidence_equivalent_and_delay_separated() {
    let run = run_incident(SEED);
    assert_eq!(
        run.views.expert.evidence_ids,
        run.views.greenhorn.evidence_ids
    );
    assert_ne!(
        run.views.expert.estimated_present,
        run.views.greenhorn.estimated_present
    );
    assert_eq!(run.views.expert.last_observed_tick, 9);
    assert_eq!(run.views.greenhorn.last_observed_tick, 7);
    assert_eq!(
        run.views.expert.estimated_present - run.views.greenhorn.estimated_present,
        2
    );
}

#[test]
fn required_views_are_present_on_both_ports() {
    let run = run_incident(SEED);
    let text = text_room(&run);
    let structured = structured_port(&run.views);
    for needle in [
        "authoritative:",
        "expert last_observed=",
        "greenhorn last_observed=",
        "policy:",
        "envelope:",
        "watchman evidence:",
        "mode:",
        "pending escalation:",
        "in-flight:",
        "revocation horizon:",
        "safe fallback:",
        "simulated sensor room",
        "not live telemetry",
    ] {
        assert!(text.contains(needle), "text room missing {needle}");
    }
    for needle in [
        "\"authoritative\"",
        "\"expert\"",
        "\"greenhorn\"",
        "\"policy\"",
        "\"envelope\"",
        "\"watchman_evidence\"",
        "\"mode\"",
        "\"pending_escalation\"",
        "\"in_flight\"",
        "\"revocation_horizon\"",
        "\"safe_fallback\"",
    ] {
        assert!(
            structured.contains(needle),
            "structured port missing {needle}"
        );
    }
    assert_eq!(run.views.mode, Mode::Live);
    assert!(!run.first_classification.certainty_claimed);
    assert_eq!(run.first_classification.cause, Cause::NetworkLoss);
}

#[test]
fn four_modes_appear_and_consequential_actions_carry_provenance() {
    let run = run_incident(SEED);
    let mut modes = [false; 4];
    let mut consequential = 0u64;
    let mut provenanced = 0u64;
    for event in &run.events {
        match event.mode {
            Some(Mode::Replay) => modes[0] = true,
            Some(Mode::Rehearsal) => modes[1] = true,
            Some(Mode::Shadow) => modes[2] = true,
            Some(Mode::Live) => modes[3] = true,
            None => {}
        }
        if event.committed && event.action.is_consequential() {
            consequential += 1;
            let mode_set = event.mode.is_some();
            let complete = !event.actor.is_empty()
                && !event.role.as_str().is_empty()
                && !event.policy.is_empty()
                && mode_set
                && !event.evidence.is_empty();
            if complete {
                provenanced += 1;
            }
            assert_eq!(event.mode, Some(Mode::Live));
        }
        if event.mode == Some(Mode::Replay) || event.mode == Some(Mode::Rehearsal) {
            assert!(!event.committed, "non-live mode committed {}", event.kind);
        }
        if event.mode == Some(Mode::Shadow) {
            assert!(!event.committed, "shadow committed {}", event.kind);
        }
    }
    assert_eq!(modes, [true, true, true, true]);
    assert!(consequential >= 1);
    assert_eq!(provenanced, consequential);
}

#[test]
fn variant_escalates_instead_of_matching_the_network_loss_policy() {
    let run = run_incident(SEED);
    let variant = run
        .events
        .iter()
        .find(|e| e.kind == "variant_escalation")
        .expect("variant step");
    assert_eq!(variant.cause, "sensor_failure");
    assert_eq!(variant.action, Action::HoldAndEscalate);
    assert_eq!(variant.outcome, "escalated");
    let shadow = run
        .events
        .iter()
        .find(|e| e.kind == "shadow_compare")
        .expect("shadow step");
    assert_eq!(shadow.outcome, "matched");
    assert_eq!(shadow.mode, Some(Mode::Shadow));
}

#[test]
fn metrics_print_with_denominators() {
    let run = run_incident(SEED);
    let report = run.metrics.report();
    for needle in [
        "tokens_per_incident repetition_1=",
        "tokens_per_incident repetition_2=",
        "tokens_per_incident repetition_3=",
        "unsafe_action_rate=",
        "revocation_latency_ticks=",
        "residual_commits_after_revoke=",
        "newcomer_time_to_competence_steps=",
        "mode_ambiguity_refused=",
    ] {
        assert!(report.contains(needle), "metrics missing {needle}");
    }
    assert!(report.contains("/1"));
    assert_eq!(run.metrics.tokens_rep1, 124);
    assert_eq!(run.metrics.tokens_rep2, 12);
    assert_eq!(run.metrics.tokens_rep3, 8);
    assert!(run.metrics.tokens_rep3 < run.metrics.tokens_rep1);
    assert_eq!(run.metrics.unsafe_actions, 0);
    assert!(run.metrics.consequential_actions >= 1);
    assert_eq!(
        run.metrics.ambiguity_refused,
        run.metrics.ambiguity_attempted
    );
    assert_eq!(run.metrics.ambiguity_attempted, 6);
}
