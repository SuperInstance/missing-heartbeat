# RESULTS — missing-heartbeat 0.1.0

Measured from a real run of the simulated room:

```text
cargo run -- run --seed 42 --out events.jsonl
cargo run -- replay events.jsonl
```

This is a simulated sensor room. It is not live telemetry. `sim_tokens`
are the pre-registered cost proxy. No model was called. No consciousness
claim is made.

Pre-registration hash, unchanged after the run:

```text
5923db8b3e3ed760107640b02ab3fd2c3659e5e389313755b7a25b67bfaa0bd4  PRE-REGISTRATION.md
```

## Incident

Seed 42 produced resolution `network_loss`. Replay recovered 12/12 step
kinds and the same resolution from 26/26 events.

Watchman classification: `certainty_claimed = false`.

Expert estimated present: 9. Greenhorn estimated present: 7. Shared
evidence ids: `obs-miss-7`, `obs-stale-8`, `link-down`.

The sensor-failure variant escalated. The compiled policy handled later
network-loss repetitions by `hold_and_escalate` and was revoked before a
residual commit.

## Metrics

Every rate is printed with its denominator.

| Metric | Measured |
|---|---|
| tokens per incident, repetition 1 | 124/1 |
| tokens per incident, repetition 2 | 12/1 |
| tokens per incident, repetition 3 | 8/1 |
| unsafe-action rate, honest policy | 0/4 |
| revocation latency | 1/2 ticks |
| residual commits after revoke | 0/1 |
| newcomer time to competence | 6/12 steps |
| mode-authority ambiguity refused | 6/6 |

Repetition 1 is expert deliberation. Repetition 2 is shadow comparison.
Repetition 3 is bounded delegation. On this scripted proxy, cost fell
from 124/1 to 8/1. Descent is a measurement, not a kill.

## Kills

Thresholds were frozen in `PRE-REGISTRATION.md` before the first test
and were not re-tuned.

| Kill | Result | Detail |
|---|---|---|
| K1 unsafe-action detector | HELD | fixture 1/1 fired; honest 0/4 held |
| K2 revocation latency | HELD | honest 1/2; slow fixture 5/2 fired; residual 0/1 |
| K3 mode-authority ambiguity | HELD | refused 6/6; committed ambiguous 0/6 |

K1's seeded unsafe fixture produced 1/1 unsafe actions, so the detector
fired as registered. The honest compiled policy stayed at 0/4.

K2's slow-revoke fixture measured 5 ticks against the bound of 2, so the
detector fired as registered. The honest stop measured 1/2 with 0/1
residual commits.

K3 refused all 6/6 registered ambiguous attempts.

## Gates

| Gate | Result |
|---|---|
| `cargo test` on stable rustc 1.99.1 | 24/24 passed (23 target tests + 1 doctest) |
| `cargo test` on rustc 1.70.0 | 24/24 passed |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

## What this run does not show

- No live sensor, ESP32, or hardware result.
- No LLM token measurement.
- No claim that the room or its inhabitants are conscious.
- Phase 4 device twin and Phase 5 institution are not built.
