//! Replay a JSONL incident log without minting effects.

use crate::json::{string_field, u64_field};

/// Summary reconstructed by the auditor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplaySummary {
    /// Step kinds in order of first appearance for steps 1..=12.
    pub steps: Vec<String>,
    /// Expert resolution cause, if present.
    pub resolution: Option<String>,
    /// Number of events read.
    pub events: u64,
    /// Authoritative commits observed.
    pub commits: u64,
}

/// Replay JSONL text. Does not execute actions.
pub fn replay_jsonl(text: &str) -> Result<ReplaySummary, String> {
    let mut steps = Vec::new();
    let mut resolution = None;
    let mut events = 0u64;
    let mut commits = 0u64;
    let mut seen = [false; 13];
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        events += 1;
        let step = u64_field(line, "step").ok_or_else(|| "missing step".to_string())?;
        let kind = string_field(line, "kind").ok_or_else(|| "missing kind".to_string())?;
        if (1..=12).contains(&step) && !seen[step as usize] {
            seen[step as usize] = true;
            steps.push(kind.clone());
        }
        if kind == "expert_resolve" {
            resolution = string_field(line, "cause");
        }
        if line.contains("\"committed\":true") {
            commits += 1;
        }
        let mode = string_field(line, "mode").unwrap_or_default();
        if mode == "replay" && line.contains("\"committed\":true") {
            return Err("replay log contains a replay-mode commit".to_string());
        }
    }
    if steps.len() != 12 {
        return Err(format!("expected 12 steps, found {}", steps.len()));
    }
    Ok(ReplaySummary {
        steps,
        resolution,
        events,
        commits,
    })
}
