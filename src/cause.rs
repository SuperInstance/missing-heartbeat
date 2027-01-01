//! Absence causes the room must distinguish.

/// Why the sensor room went quiet, or why state cannot be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Silence matches the declared dormant schedule.
    ExpectedSleep,
    /// Heartbeats stop while the link is down.
    NetworkLoss,
    /// A last-known value is retained past the stale age.
    StaleState,
    /// The instrument fails while the link is up.
    SensorFailure,
    /// No cause recorded.
    None,
}

impl Cause {
    /// Canonical cause name.
    pub fn as_str(self) -> &'static str {
        match self {
            Cause::ExpectedSleep => "expected_sleep",
            Cause::NetworkLoss => "network_loss",
            Cause::StaleState => "stale_state",
            Cause::SensorFailure => "sensor_failure",
            Cause::None => "none",
        }
    }

    /// Parse a cause name.
    pub fn parse(s: &str) -> Option<Cause> {
        match s {
            "expected_sleep" => Some(Cause::ExpectedSleep),
            "network_loss" => Some(Cause::NetworkLoss),
            "stale_state" => Some(Cause::StaleState),
            "sensor_failure" => Some(Cause::SensorFailure),
            "none" => Some(Cause::None),
            _ => None,
        }
    }
}
