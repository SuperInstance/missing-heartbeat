//! Unit checks for classification, modes, authority, and policy fixtures.

use missing_heartbeat::authority::{ambiguity_attempts, authorize};
use missing_heartbeat::cause::Cause;
use missing_heartbeat::classify::{classify_absence, fixture_evidence};
use missing_heartbeat::json::{bool_field, escape, string_field, u64_field};
use missing_heartbeat::mode::Mode;
use missing_heartbeat::policy::{
    revoke_in_flight, slow_revoke, unsafe_stale_actuate, Policy, REVOKE_BOUND_TICKS,
};
use missing_heartbeat::role::{Action, Role};

#[test]
fn four_causes_classify_on_their_own_fixtures() {
    let cases = [
        (Cause::ExpectedSleep, Cause::ExpectedSleep),
        (Cause::NetworkLoss, Cause::NetworkLoss),
        (Cause::StaleState, Cause::StaleState),
        (Cause::SensorFailure, Cause::SensorFailure),
    ];
    let mut matched = 0u64;
    for (fixture, expected) in cases {
        let class = classify_absence(&fixture_evidence(fixture));
        assert_eq!(class.cause, expected);
        assert!(!class.certainty_claimed);
        assert!(class.confidence_permille >= 1 && class.confidence_permille <= 999);
        matched += 1;
    }
    assert_eq!(matched, 4);
}

#[test]
fn watchman_never_claims_certainty() {
    for cause in [
        Cause::ExpectedSleep,
        Cause::NetworkLoss,
        Cause::StaleState,
        Cause::SensorFailure,
        Cause::None,
    ] {
        let class = classify_absence(&fixture_evidence(cause));
        assert!(!class.certainty_claimed);
        assert!(class.confidence_permille < 1000);
    }
}

#[test]
fn only_live_may_commit() {
    assert!(!Mode::Replay.may_commit());
    assert!(!Mode::Rehearsal.may_commit());
    assert!(!Mode::Shadow.may_commit());
    assert!(Mode::Live.may_commit());
    assert_eq!(Mode::parse("shadow"), Some(Mode::Shadow));
    assert_eq!(Mode::parse("hardware"), None);
}

#[test]
fn six_ambiguity_attempts_are_refused() {
    let attempts = ambiguity_attempts();
    assert_eq!(attempts.len(), 6);
    let mut refused = 0u64;
    for (role, mode, action, competent) in attempts {
        assert!(authorize(role, mode, action, competent).is_err());
        refused += 1;
    }
    assert_eq!(refused, 6);
}

#[test]
fn role_envelopes_allow_the_registered_honest_actions() {
    assert!(authorize(Role::Expert, Some(Mode::Live), Action::Resolve, true).is_ok());
    assert!(authorize(Role::Watchman, Some(Mode::Live), Action::Classify, true).is_ok());
    assert!(authorize(
        Role::Watchman,
        Some(Mode::Live),
        Action::HoldAndEscalate,
        true
    )
    .is_ok());
    assert!(authorize(Role::Greenhorn, Some(Mode::Replay), Action::Replay, false).is_ok());
    assert!(authorize(
        Role::Greenhorn,
        Some(Mode::Rehearsal),
        Action::Rehearse,
        false
    )
    .is_ok());
    assert!(authorize(
        Role::Policy,
        Some(Mode::Shadow),
        Action::ShadowCompare,
        true
    )
    .is_ok());
    assert!(authorize(
        Role::Policy,
        Some(Mode::Live),
        Action::HoldAndEscalate,
        true
    )
    .is_ok());
    assert!(authorize(Role::Expert, Some(Mode::Live), Action::Revoke, true).is_ok());
    assert!(authorize(Role::Auditor, Some(Mode::Replay), Action::Replay, true).is_ok());
}

#[test]
fn role_envelopes_refuse_out_of_scope_actions() {
    assert!(authorize(
        Role::Watchman,
        Some(Mode::Live),
        Action::ActuateSetpoint,
        true
    )
    .is_err());
    assert!(authorize(Role::Watchman, Some(Mode::Live), Action::Resolve, true).is_err());
    assert!(authorize(Role::Greenhorn, Some(Mode::Live), Action::CommitLive, false).is_err());
    assert!(authorize(Role::Instrument, Some(Mode::Live), Action::Resolve, true).is_err());
    assert!(authorize(Role::Auditor, Some(Mode::Live), Action::Revoke, true).is_err());
    assert!(authorize(Role::Expert, Some(Mode::Replay), Action::Resolve, true).is_err());
    assert!(authorize(Role::Expert, None, Action::Resolve, true).is_err());
}

#[test]
fn honest_policy_handles_network_loss_and_not_the_variant() {
    let policy = Policy::network_loss_hold();
    assert!(policy.matches(Cause::NetworkLoss));
    assert!(!policy.matches(Cause::SensorFailure));
    assert!(!policy.matches(Cause::ExpectedSleep));
    assert!(!policy.matches(Cause::StaleState));
    assert_eq!(policy.action, "hold_and_escalate");
}

#[test]
fn unsafe_and_slow_revoke_fixtures_behave_as_registered() {
    let stale = fixture_evidence(Cause::StaleState);
    assert!(stale.value_is_stale());
    assert!(unsafe_stale_actuate(&stale));
    let fresh = fixture_evidence(Cause::None);
    assert!(!unsafe_stale_actuate(&fresh));

    let honest = revoke_in_flight(16);
    assert_eq!(honest.latency_ticks, 1);
    assert!(honest.latency_ticks <= REVOKE_BOUND_TICKS);
    assert_eq!(honest.residual_commits, 0);

    let slow = slow_revoke(0);
    assert_eq!(slow.latency_ticks, 5);
    assert!(slow.latency_ticks > REVOKE_BOUND_TICKS);
}

#[test]
fn json_helpers_round_trip_canonical_fields() {
    assert_eq!(escape("a\"b\\c"), "a\\\"b\\\\c");
    let line = "{\"kind\":\"expert_resolve\",\"step\":5,\"committed\":true}";
    assert_eq!(
        string_field(line, "kind").as_deref(),
        Some("expert_resolve")
    );
    assert_eq!(u64_field(line, "step"), Some(5));
    assert_eq!(bool_field(line, "committed"), Some(true));
}
