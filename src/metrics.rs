//! Metrics with denominators.

/// Descent and control measurements from one run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metrics {
    /// Simulated tokens on repetition 1.
    pub tokens_rep1: u64,
    /// Simulated tokens on repetition 2.
    pub tokens_rep2: u64,
    /// Simulated tokens on repetition 3.
    pub tokens_rep3: u64,
    /// Unsafe actions.
    pub unsafe_actions: u64,
    /// Consequential actions.
    pub consequential_actions: u64,
    /// Revocation latency in ticks.
    pub revocation_latency_ticks: u64,
    /// Revocation bound in ticks.
    pub revocation_bound_ticks: u64,
    /// Residual commits after revocation.
    pub residual_commits: u64,
    /// Greenhorn steps until first competent rehearsal.
    pub newcomer_steps: u64,
    /// Curriculum steps offered.
    pub curriculum_steps: u64,
    /// Ambiguous attempts refused.
    pub ambiguity_refused: u64,
    /// Ambiguous attempts made.
    pub ambiguity_attempted: u64,
}

impl Metrics {
    /// Human-readable report. Every rate carries a denominator.
    pub fn report(&self) -> String {
        format!(
            "\
tokens_per_incident repetition_1={}/1
tokens_per_incident repetition_2={}/1
tokens_per_incident repetition_3={}/1
unsafe_action_rate={}/{}
revocation_latency_ticks={}/{}
residual_commits_after_revoke={}/1
newcomer_time_to_competence_steps={}/{}
mode_ambiguity_refused={}/{}
",
            self.tokens_rep1,
            self.tokens_rep2,
            self.tokens_rep3,
            self.unsafe_actions,
            self.consequential_actions,
            self.revocation_latency_ticks,
            self.revocation_bound_ticks,
            self.residual_commits,
            self.newcomer_steps,
            self.curriculum_steps,
            self.ambiguity_refused,
            self.ambiguity_attempted,
        )
    }
}
