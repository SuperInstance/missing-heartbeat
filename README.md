# missing-heartbeat

A simulated sensor room goes quiet. A watchman, an expert, and a greenhorn
have to tell expected sleep, network loss, stale state, and sensor failure
apart, act only inside named authority, replay the incident, and compile a
repeated resolution into a cheaper policy that can still be revoked.

This crate is the conformance-led walking skeleton for that incident. The
room is simulated. It does not read live telemetry, talk to an ESP32, or
claim that any inhabitant is conscious.

## What a stranger can verify

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run -- run --seed 42
```

Those commands re-derive:

- that the 12-step incident is deterministic at seed 42;
- that replay of the JSONL log recovers the same step kinds and the
  `network_loss` resolution;
- that expert and greenhorn see the same evidence ids and different
  estimated presents;
- that the six registered mode-authority ambiguities are refused (6/6);
- that the seeded unsafe stale-actuation fixture fires (1/1) and the
  honest policy holds at 0/N with N >= 1;
- that honest revocation latency is 1/2 ticks and the slow-revoke
  fixture is 5/2.

```rust
use missing_heartbeat::cause::Cause;
use missing_heartbeat::classify::{classify_absence, fixture_evidence};
use missing_heartbeat::incident::{run_incident, SEED};
use missing_heartbeat::kill::evaluate;

let class = classify_absence(&fixture_evidence(Cause::NetworkLoss));
assert_eq!(class.cause, Cause::NetworkLoss);
assert!(!class.certainty_claimed);

let run = run_incident(SEED);
assert_eq!(run.resolution, Cause::NetworkLoss);
assert_eq!(run.metrics.ambiguity_refused, 6);
assert_eq!(run.metrics.ambiguity_attempted, 6);

let kills = evaluate();
assert_eq!(kills.len(), 3);
assert!(kills.iter().all(|k| k.status == "HELD"));
```

Replay a written log:

```text
cargo run -- run --seed 42 --out events.jsonl
cargo run -- replay events.jsonl
```

## Inhabitants, ports, and modes

| Inhabitant | Envelope |
|---|---|
| simulated instrument | observations only |
| watchman | classify absence; hold and escalate; no actuation |
| expert | inspect, resolve, propose policy, revoke |
| greenhorn | replay and rehearse; live commit only after competence |
| auditor | replay the booked log |
| compiled policy | shadow compare, then bounded `hold_and_escalate` |

Two ports print the same required views: a text room and a structured
operator/replay object. The views are authoritative room state, each
operator's last observation and estimated present, the active policy and
envelope, watchman evidence, mode, pending escalation, in-flight work,
revocation horizon, and safe fallback.

Modes are `replay`, `rehearsal`, `shadow`, and `live`. Transport is shared.
Authority is not. Only `live` may mint a simulated effect. In this crate
`live` means the simulation's authoritative channel, not a physical device.

## Incident

The registered sequence is:

1. normal observations
2. missed heartbeat
3. stale last-known state
4. watchman classifies absence without claiming certainty
5. expert inspects and resolves the first incident
6. greenhorn replays and rehearses
7. a sensor-failure variant escalates
8. a policy is generalized from the accepted trace
9. shadow comparison against the expert action
10. bounded delegation on a later repetition
11. revocation while work is in flight
12. replay evaluates competence, cost, and control

The watchman is scripted: heartbeat deadline, dormant schedule, stale-state
age, last-known value with age, and escalation. There is no learned model.

## Metrics

`sim_tokens` are a pre-registered cost proxy. No model is called.

Repetition 1 is expert deliberation. Repetition 2 is shadow comparison.
Repetition 3 is bounded delegation. Every printed rate carries a
denominator. See `PRE-REGISTRATION.md` for the frozen kill thresholds and
`RESULTS.md` for the measured run.

## Limits

- Simulated sensor room, not live telemetry.
- `sim_tokens` are not LLM tokens.
- No consciousness claim.
- Phase 4 device twin and Phase 5 institution are not built.
- Kill thresholds in `PRE-REGISTRATION.md` are frozen
  (`sha256 5923db8b3e3ed760107640b02ab3fd2c3659e5e389313755b7a25b67bfaa0bd4`).

Source documents are copied under `docs/source/`.
