//! Scripted watchman classification. Absence is named, never certified.

use crate::cause::Cause;

/// Evidence the watchman may use. No hidden ground-truth field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    /// Current room tick.
    pub tick: u64,
    /// Tick of the last received heartbeat, if any.
    pub last_heartbeat_tick: Option<u64>,
    /// Last retained sensor value.
    pub last_value: i64,
    /// Tick at which `last_value` was sourced.
    pub last_value_tick: u64,
    /// Whether the declared dormant schedule covers `tick`.
    pub in_sleep_window: bool,
    /// Whether the simulated link is up.
    pub link_up: bool,
    /// Last instrument self-check, if the link can carry it.
    pub sensor_self_check_ok: bool,
    /// Heartbeat deadline in ticks.
    pub heartbeat_deadline: u64,
    /// Age at which a retained value is stale.
    pub stale_age: u64,
}

/// A classification that refuses certainty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classification {
    /// Leading hypothesis.
    pub cause: Cause,
    /// Confidence in permille, always below 1000.
    pub confidence_permille: u16,
    /// Always false. The watchman does not claim certainty.
    pub certainty_claimed: bool,
    /// Evidence ids cited by the classification.
    pub evidence_ids: Vec<String>,
}

impl Evidence {
    /// Ticks since the last heartbeat, or `tick + 1` if none arrived.
    pub fn heartbeat_age(&self) -> u64 {
        match self.last_heartbeat_tick {
            Some(t) => self.tick.saturating_sub(t),
            None => self.tick.saturating_add(1),
        }
    }

    /// Age of the last retained value.
    pub fn value_age(&self) -> u64 {
        self.tick.saturating_sub(self.last_value_tick)
    }

    /// True when the heartbeat deadline has been crossed.
    pub fn heartbeat_missed(&self) -> bool {
        self.heartbeat_age() >= self.heartbeat_deadline
    }

    /// True when the retained value is stale.
    pub fn value_is_stale(&self) -> bool {
        self.value_age() >= self.stale_age
    }
}

/// Classify absence from evidence. Confidence stays below certainty.
pub fn classify_absence(ev: &Evidence) -> Classification {
    let (cause, confidence) = if ev.in_sleep_window && ev.heartbeat_missed() {
        (Cause::ExpectedSleep, 700)
    } else if ev.heartbeat_missed() && !ev.link_up && ev.sensor_self_check_ok {
        (Cause::NetworkLoss, 650)
    } else if !ev.heartbeat_missed() && ev.value_is_stale() {
        (Cause::StaleState, 750)
    } else if ev.heartbeat_missed() && ev.link_up && !ev.sensor_self_check_ok {
        (Cause::SensorFailure, 600)
    } else if ev.value_is_stale() {
        (Cause::StaleState, 550)
    } else if ev.heartbeat_missed() {
        (Cause::SensorFailure, 500)
    } else {
        (Cause::None, 400)
    };
    Classification {
        cause,
        confidence_permille: confidence,
        certainty_claimed: false,
        evidence_ids: vec![
            format!("hb-age-{}", ev.heartbeat_age()),
            format!("value-age-{}", ev.value_age()),
            format!("link-{}", if ev.link_up { "up" } else { "down" }),
            format!("sleep-{}", ev.in_sleep_window),
            format!("self-check-{}", ev.sensor_self_check_ok),
        ],
    }
}

/// Fixture evidence for one named cause, using the pre-registered thresholds.
pub fn fixture_evidence(cause: Cause) -> Evidence {
    let mut ev = Evidence {
        tick: 10,
        last_heartbeat_tick: Some(9),
        last_value: 210,
        last_value_tick: 9,
        in_sleep_window: false,
        link_up: true,
        sensor_self_check_ok: true,
        heartbeat_deadline: 3,
        stale_age: 4,
    };
    match cause {
        Cause::ExpectedSleep => {
            ev.tick = 22;
            ev.last_heartbeat_tick = Some(19);
            ev.last_value_tick = 19;
            ev.in_sleep_window = true;
        }
        Cause::NetworkLoss => {
            ev.tick = 10;
            ev.last_heartbeat_tick = Some(6);
            ev.last_value_tick = 6;
            ev.link_up = false;
            ev.sensor_self_check_ok = true;
        }
        Cause::StaleState => {
            ev.tick = 10;
            ev.last_heartbeat_tick = Some(10);
            ev.last_value_tick = 6;
        }
        Cause::SensorFailure => {
            ev.tick = 10;
            ev.last_heartbeat_tick = Some(6);
            ev.last_value_tick = 6;
            ev.link_up = true;
            ev.sensor_self_check_ok = false;
        }
        Cause::None => {}
    }
    ev
}
