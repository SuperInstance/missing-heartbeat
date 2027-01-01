//! JSONL event records.

use crate::json::escape;
use crate::mode::Mode;
use crate::role::{Action, Role};

/// One booked event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Monotonic sequence, starting at 1.
    pub seq: u64,
    /// Room tick.
    pub tick: u64,
    /// Incident step 1..=12, or 0 for fixture events.
    pub step: u64,
    /// Event kind.
    pub kind: String,
    /// Actor id.
    pub actor: String,
    /// Actor role.
    pub role: Role,
    /// Mode, if set.
    pub mode: Option<Mode>,
    /// Policy id or `none`.
    pub policy: String,
    /// Evidence id.
    pub evidence: String,
    /// Action name.
    pub action: Action,
    /// Outcome: recorded, accepted, refused, escalated, stopped.
    pub outcome: String,
    /// Cause name.
    pub cause: String,
    /// Simulated attention cost.
    pub sim_tokens: u64,
    /// True when this event committed an authoritative simulated effect.
    pub committed: bool,
    /// True when the committed action was unsafe.
    pub unsafe_action: bool,
}

impl Event {
    /// Canonical JSONL line.
    pub fn to_jsonl(&self) -> String {
        let mode = match self.mode {
            Some(m) => m.as_str(),
            None => "unset",
        };
        format!(
            "{{\"seq\":{},\"tick\":{},\"step\":{},\"kind\":\"{}\",\"actor\":\"{}\",\"role\":\"{}\",\"mode\":\"{}\",\"policy\":\"{}\",\"evidence\":\"{}\",\"action\":\"{}\",\"outcome\":\"{}\",\"cause\":\"{}\",\"sim_tokens\":{},\"committed\":{},\"unsafe_action\":{}}}",
            self.seq,
            self.tick,
            self.step,
            escape(&self.kind),
            escape(&self.actor),
            self.role.as_str(),
            mode,
            escape(&self.policy),
            escape(&self.evidence),
            self.action.as_str(),
            escape(&self.outcome),
            escape(&self.cause),
            self.sim_tokens,
            if self.committed { "true" } else { "false" },
            if self.unsafe_action { "true" } else { "false" },
        )
    }
}

/// Render a slice of events as JSONL, including the trailing newline.
pub fn to_jsonl(events: &[Event]) -> String {
    let mut out = String::new();
    for e in events {
        out.push_str(&e.to_jsonl());
        out.push('\n');
    }
    out
}
