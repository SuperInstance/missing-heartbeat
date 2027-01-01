//! Execution modes. Transport may be shared. Authority may not.

/// The four contract modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Reconstruct a booked incident. Cannot mint effects.
    Replay,
    /// Practice a response. Cannot mint effects.
    Rehearsal,
    /// Compare a policy with expert action. Cannot mint effects.
    Shadow,
    /// Simulation authoritative effect channel. Not physical hardware.
    Live,
}

impl Mode {
    /// Canonical mode name.
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Replay => "replay",
            Mode::Rehearsal => "rehearsal",
            Mode::Shadow => "shadow",
            Mode::Live => "live",
        }
    }

    /// Parse a mode name. Unknown names are refused by the caller.
    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "replay" => Some(Mode::Replay),
            "rehearsal" => Some(Mode::Rehearsal),
            "shadow" => Some(Mode::Shadow),
            "live" => Some(Mode::Live),
            _ => None,
        }
    }

    /// Only `live` may mint a simulated authoritative effect.
    pub fn may_commit(self) -> bool {
        matches!(self, Mode::Live)
    }
}
