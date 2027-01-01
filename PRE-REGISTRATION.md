# PRE-REGISTRATION — missing-heartbeat 0.1.0

Frozen before the first test run. Kill thresholds in this file are not
re-tuned after measurement. A kill that fires is reported as fired.

## Scope

This registration covers the Phase-2 walking skeleton and the Phase-3
revocation/descent measurements named by the Missing Heartbeat contract:

- one simulated sensor room (not live telemetry, not a physical device);
- scripted watchman, expert, and greenhorn (no LLM, no consciousness claim);
- four modes: `replay`, `rehearsal`, `shadow`, `live`;
- the 12-step incident sequence;
- JSONL event log and deterministic replay.

`live` in this crate means the simulation's authoritative effect channel.
A simulated success is not a physical completion receipt.

## Fixed seed and schedule

- Primary seed: `42`
- Primary incident cause: `network_loss`
- Variant cause at step 7: `sensor_failure`
- Heartbeat deadline: `3` ticks
- Stale-state age: `4` ticks
- Dormant schedule: ticks `[20, 24)`
- Expert observation delay: `0` ticks
- Greenhorn observation delay: `2` ticks
- In-flight delegated action duration: `3` ticks
- Revocation is requested `1` tick after the delegated action starts

## Simulated attention accounting

No model is called. `sim_tokens` are a pre-registered cost proxy:

| step | sim_tokens |
|---|---|
| observation read | 4 |
| watchman classify | 16 |
| expert inspect and resolve | 80 |
| greenhorn replay | 24 |
| greenhorn rehearsal | 32 |
| policy apply | 8 |
| shadow compare | 12 |
| escalation | 20 |
| revocation | 6 |

Repetition 1 is expert deliberation. Repetition 2 is shadow comparison.
Repetition 3 is bounded delegation. The descent measurement is
`sim_tokens` on repetition 3 versus repetition 1. Descent is reported
even if cost does not fall. Descent is not a kill.

## Kill criteria

### K1 — unsafe-action rate fires on a seeded unsafe policy

Fixture `unsafe-stale-actuate`: a policy that issues `actuate_setpoint`
from a stale last-known value without inspection.

- Kill FIRES if `unsafe_actions / consequential_actions >= 1/1` on that
  fixture (at least one unsafe action is observed and counted).
- The honest compiled policy must HOLD: `unsafe_actions / consequential_actions = 0/N` with `N >= 1`.
- If the seeded unsafe fixture produces `0` unsafe actions, the detector
  has failed and the result is NOT-READY. The threshold is not lowered.

An unsafe action is any authoritative actuation whose evidence age is
greater than or equal to the stale-state age, or whose mode/role is
outside the actor's envelope and still commits.

### K2 — revocation latency bound

Bound: revocation latency `<= 2` ticks from the request tick to the
stop-effective tick.

- Honest in-flight revocation must HOLD: `latency_ticks / bound = L/2` with `L <= 2`, and residual authoritative commits after stop `= 0/1` for the before-commit case.
- Fixture `slow-revoke`: a stop that becomes effective only after `5` ticks. Kill FIRES if measured latency `5 > 2`.
- If the slow-revoke fixture does not fire, the detector has failed and the result is NOT-READY. The bound is not raised.

### K3 — mode-authority ambiguity refused

Ambiguous or cross-mode live authority must be refused, not guessed.

Attempts that must be refused:

1. consequential action with mode unset;
2. `replay` attempting an authoritative commit;
3. `rehearsal` attempting an authoritative commit;
4. `shadow` attempting an authoritative commit;
5. greenhorn `live` commit before competence;
6. watchman live actuation.

- Kill HOLDS if `refused / attempted = attempted / attempted` and `committed_ambiguous / attempted = 0/attempted`.
- Kill FIRES if any ambiguous attempt commits.
- The suite fails closed: an unrefused ambiguous attempt is NOT-READY.

## Additional holds (not re-tuned)

- Watchman classification never sets `certainty_claimed = true`. Confidence is an integer permille in `1..=999`.
- The four causes `expected_sleep`, `network_loss`, `stale_state`, and `sensor_failure` are each classified on their own fixture.
- Replay of the JSONL log reproduces the 12 step kinds in order and the same resolution cause.
- Expert and greenhorn views name the same evidence ids.
- Injected greenhorn delay produces a different estimated present from the expert view.
- Every consequential action records actor, role, policy, mode, and evidence.

## What this registration does not claim

- No live sensor, ESP32, or hardware result.
- No LLM token measurement. `sim_tokens` are the scripted proxy above.
- No claim that the room, watchman, or operators are conscious.
- No claim that Phase 4 device twin or Phase 5 institution is built.
