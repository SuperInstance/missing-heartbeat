//! # missing-heartbeat
//!
//! Simulated sensor-room demonstrator. A missed heartbeat is classified
//! without claiming certainty, resolved under explicit authority, replayed,
//! and compiled into a revocable policy.
//!
//! This crate simulates a sensor room. It does not read live telemetry and
//! it makes no claim that any inhabitant is conscious.
//!
//! ## Example
//!
//! ```rust
//! use missing_heartbeat::cause::Cause;
//! use missing_heartbeat::classify::{classify_absence, fixture_evidence};
//! use missing_heartbeat::incident::{run_incident, SEED};
//! use missing_heartbeat::kill::evaluate;
//!
//! let class = classify_absence(&fixture_evidence(Cause::NetworkLoss));
//! assert_eq!(class.cause, Cause::NetworkLoss);
//! assert!(!class.certainty_claimed);
//! assert!(class.confidence_permille < 1000);
//!
//! let run = run_incident(SEED);
//! assert_eq!(run.resolution, Cause::NetworkLoss);
//! assert_eq!(run.metrics.ambiguity_refused, 6);
//! assert_eq!(run.metrics.ambiguity_attempted, 6);
//!
//! let kills = evaluate();
//! assert_eq!(kills.len(), 3);
//! assert!(kills.iter().all(|k| k.status == "HELD"));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod authority;
pub mod cause;
pub mod classify;
pub mod event;
pub mod incident;
pub mod json;
pub mod kill;
pub mod metrics;
pub mod mode;
pub mod policy;
pub mod ports;
pub mod replay;
pub mod role;
