# Demonstrators and Staged Consolidation Roadmap

## Strategic direction

The next move should not be another room kernel, agent framework, ledger, vector store, or GPU runtime. It should be a **conformance-led vertical slice** that joins proven components and tests the attention-compilation thesis.

The recommended demonstrator is deliberately small:

> **The Missing Heartbeat:** a sensor room goes quiet. A watchman, an expert, and a greenhorn must distinguish expected sleep, network loss, stale state, and sensor failure; act within explicit authority; replay what happened; and compile later repetitions into cheaper, revocable behavior.

This scenario is small enough to implement and rich enough to test the program’s central claims.

## Demonstrator contract

### Inhabitants

- one simulated instrument, later one optional ESP32-class device;
- one resident watchman NPC;
- one expert operator;
- one greenhorn operator;
- one auditor or replay client;
- optionally, an external model used only for novel exceptions.

### Ports

At minimum:

1. a human-readable text room;
2. a compact structured operator/replay port.

Add a tiny-device or MCP-facing profile only after the first two preserve the contract.

### Modes

- `replay`
- `rehearsal`
- `shadow`
- `live`

Simulation and live execution may share transport and semantics. They may not share ambiguous authority.

### Incident sequence

```text
normal observations
→ missed heartbeat
→ stale last-known state
→ watchman classifies absence without claiming certainty
→ expert inspects evidence and resolves the first incident
→ greenhorn replays and rehearses the same case
→ a variant triggers escalation
→ a proposed policy is generalized from accepted traces
→ shadow repetitions compare policy with expert action
→ bounded delegation handles a later repetition
→ revocation is requested while work is in flight
→ replay evaluates competence, cost, and control
```

### Required views

- authoritative room state;
- each operator’s last observed state and estimated present;
- the active policy and its authority envelope;
- evidence and provenance behind an NPC answer;
- live/replay/rehearsal mode;
- pending escalation and in-flight work;
- revocation horizon and safe fallback.

If the demonstration only shows a dramatic narrative and a successful action, it has not tested the architecture.

## Phase 0 — Establish the evidence and vocabulary floor

### Goal

Stop incompatible names and unverified claims from becoming the foundation of the integration.

### Actions

1. Freeze a small candidate set and record commit/source-archive provenance.
2. Create a vocabulary reconciliation table for:
   - room, session, cell, resident, operator;
   - event, observation, tile, delta, claim, receipt;
   - tick, wake, fold, step, deadline, heartbeat;
   - decision, roll, projection, escalation;
   - live, simulation, replay, rehearsal, shadow;
   - active, superseded, retracted, stale, absent.
3. Inventory existing tests and separate locally reproduced results from project-reported results.
4. Select candidate ledgers by adversarial fixtures rather than architecture prose.
5. Add vision-specific atlas classifications: room/world, device, twin, port, evidence, conformance, and demonstrator.
6. Preserve recovery copies and early versions as provenance, but exclude them from the default dependency candidate set.

### Candidate evidence to use

- whole-house-quilt protocols and adjudicated design;
- plato-vessel-core’s tested MVP room lifecycle, ordering, and WAL;
- JEV Quilt’s exactness, replay, and decision laws;
- Quilt Rust’s golden-vector and crash-test patterns;
- Stitch’s 174-test Python implementation and explicitly narrow cross-language parity;
- AELMA’s canonical twin suite and watcher/narrator seams;
- vessel-room-navigator’s addressed alarm-warp and terrain’s true-state/shadow split;
- plato-room-code-review’s enforced-room semantics;
- slack-water’s parity and provenance discipline.

### Exit criteria

- one versioned glossary with explicit mappings and rejected ambiguities;
- one evidence table for every candidate component;
- no unresolved duplicate meaning for `TICK`, `ROLL`, `ACK`, `state hash`, or `room` in the proposed seam;
- a documented decision on which ledger candidates enter the conformance bake-off.

## Phase 1 — Build the conformance kit before the product runtime

### Goal

Define the relations that must port before choosing which implementation should host them.

### Minimum fixture families

1. **Identity and lifecycle:** stable room/object/operator/event IDs; active, superseded, and retracted records.
2. **Addressed perception:** full readout, delta, heartbeat, cursor gap, evidence expansion.
3. **Action adjudication:** proposal, acceptance, refusal, partial completion, completion, and idempotent retry.
4. **Time:** source time, observation time, receipt time, deadline, stale estimate.
5. **Mode:** replay, rehearsal, shadow, live; forbidden mode transitions.
6. **Authority:** role, capability, policy version, commit point, compensation, revocation.
7. **Evidence:** source references, causal parents, correction and retraction propagation.
8. **Recovery:** crash before/after acknowledgement, torn write, reconnect, duplicate and reordered delivery.

### Receiver fixtures

- verbose JSON/text;
- compact binary or tile representation;
- limited-context scripted operator;
- replay/audit client.

### Adversarial transport fixtures

- delay and jitter;
- loss and duplication;
- reordering;
- stale heartbeat;
- partition and reconnection;
- unknown schema/capability versions;
- malformed and unauthorized actions.

### Exit criteria

- golden fixtures pass in at least two independent implementations;
- every lossy projection carries a route to source evidence;
- no test permits rehearsal or replay to emit live authority;
- a second implementation can fail the suite without importing the reference runtime.

This suite becomes the convergence mechanism for the wider room and polyglot repository families.

## Phase 2 — Implement the Missing Heartbeat walking skeleton

### Goal

Demonstrate the complete room/session/evidence/mode loop with no learned world model and no GPU dependency.

### Recommended component posture

| Concern | Starting point | Integration posture |
|---|---|---|
| Room semantics | whole-house-quilt manifests/tick/send-receive | Treat as candidate contract, not finished runtime |
| MVP room host | plato-vessel-core | Reuse its tested tile lifecycle, Lamport ordering, WAL, and device halves behind the common contract; add verified identity and sessions rather than assuming them |
| Decision/replay floor | JEV Quilt | Test behind an adapter as the candidate kernel; do not rewrite its laws into a new engine or treat it as a competing room host |
| Evidence mint | Quilt Rust, Stitch, JEV books as candidates | Select only after crash/conformance fixtures; Stitch’s current parity is two fixed Python↔Rust vectors, not full runtime parity |
| Telemetry and watchers | AELMA TwinCore/WatcherRegistry | Use its simulator and deterministic watcher as an application-side donor behind an adapter; preserve its dependency and package-collision caveats |
| Addressed room projection | vessel-room-navigator | Reuse the room-manifest and alarm click-warp pattern, not its placeholder cameras, gauges, or canned chat |
| Shadow rendering | terrain | Optional second projection after the text/structured ports pass; preserve true-state/shadow separation |
| Public fold | synoptic-sheet pattern | Render ledger state and losing claims live; the repository’s own static sheet lacks its writer |
| Enforced policies | plato-room-code-review patterns | Reuse enforcement concepts; generalize only what the incident needs |
| Semantic instrument | engine-ensign | Reuse dials, signal-room history, guards, and sparse narration |
| Model operators | casting-call | Cast watchman/expert/greenhorn roles and record fallbacks |
| Async work | agent-inbox | Optional off-channel task seam; retain Git-native receipts |
| Model-output validation | slack-water patterns | Borrow deterministic repair/parity discipline, not the ocean application |
| Memory | JEV books plus selected Exocortex/JEV-semantic mechanisms | Keep evidence, derived memory, and answer policy separate |

This is a shortlist for evaluation, not a directive to import every repository into one process. Small adapters and fixtures are preferable to a big-bang dependency merge. The component posture is **vessel-core hosts; JEV kernels behind an adapter; AELMA, navigator, terrain, and sheet patterns donate application and projection mechanisms**.

A minimal application slice inside the same program is **one room, one watcher, one ledger, one sheet**: simulated AELMA telemetry fires one deterministic watcher; the firing preempts the relevant room view, becomes an evidence-linked Stitch effect, and appears in a live synoptic projection. Every component has individual evidence, but the stitching is new and must be tested. This slice does not replace the full Missing Heartbeat requirements for expert/greenhorn teaching, attention descent, and revocation.

### Non-learned baseline

The first watchman should be scripted:

- heartbeat deadline;
- explicit dormant schedule;
- stale-state marker;
- last-known-good value with age;
- simple escalation thresholds;
- no actuation beyond a safe simulated command;
- complete event logging.

This baseline is the control against which LLM and JEPA components must demonstrate added value.

### Exit criteria

- the full incident runs deterministically in replay;
- expert and greenhorn receive different but evidence-equivalent views;
- injected delay produces visible perceived-present differences;
- every consequential action has actor, role, policy, mode, and evidence;
- an auditor can explain the incident without invoking an LLM.

## Phase 3 — Test attention descent and revocation

### Goal

Turn the first expert resolution into reusable machinery and measure whether the room actually improves.

### Descent path

```text
expert trace
→ candidate procedure
→ generalized trigger/rule
→ shadow comparison
→ bounded local or server-side deck
→ monitored operation
→ drift/exception escalation
→ revision or retirement
```

Pincher’s implemented reflex engine and portable state, character-build’s ability ladder, Saddle’s implemented frozen configurations/ledger/night-cycle review, and JEV booked decisions are candidate mechanisms. They should be evaluated against the same incident traces rather than integrated by brand. The currently specified Pincher→Saddle event return path is incomplete, so closing that evidence loop is itself an experiment.

### Required experimental conditions

1. first occurrence handled by expert deliberation;
2. repeated identical occurrence;
3. paraphrased room description;
4. a different operator model;
5. a plausible fault variant that should not match the reflex;
6. disconnection during delegated action;
7. revocation before commit and after a downstream effect.

### Core result: the descent curve

Plot by repetition number:

- external calls and tokens;
- total operator minutes;
- p50/p95 resolution latency;
- success and safe-refusal rates;
- escalation precision/recall;
- audit and correction cost;
- newcomer comprehension;
- revocation latency and residual effects.

### Exit criteria

- net cost falls across repetitions after including review and audit;
- quality and calibration do not degrade beyond a declared bound;
- the policy survives paraphrase and at least one model substitution;
- the novel variant escalates rather than falsely matching;
- stop behavior meets the declared revocation envelope;
- the greenhorn can explain and safely supervise the deck.

### Redirect conditions

If the policy saves tokens but fails control or legibility, do not add a larger model. Fix the event, authority, and teaching representations first.

## Phase 4 — Add a shadow device, then bounded live authority

### Goal

Test the twin and safety claims against a real imperfect endpoint without making physical actuation a prerequisite for earlier research.

### Stage 4A: shadow device

- connect the device as an observation source;
- inhibit live actuation;
- compare physical observations with replay and simulation;
- record clock quality, queueing, sleep, stale state, and reconnect behavior;
- map presence to standard vocabulary where useful.

### Stage 4B: bounded live action

- typed action schema and range checks;
- local deterministic interlocks;
- signed, versioned policy/firmware artifacts;
- bounded action burst and deadline;
- safe local fallback on room/network/model failure;
- explicit live admission and completion receipt;
- post-effect compensation where physically meaningful.

### Candidate edge work

Use engine-ensign for instrument semantics, plato-serialize or QuiltWire for one compact profile, and the strongest recovered ESP32/Quilt device components that pass the same fixtures. `openconstruct-esp32` and `quilt-rust/firmware/esp32-cell` provide real edge pieces; the latter is explicitly untested on silicon. The authenticated device→room gateway between them and the room host must be built and tested as a narrow adapter—`openconstruct-hub` contains no implementation. OpenConstruct’s parsing regression should remain a permanent negative fixture. For bounded actuation, evaluate boat-agent’s single envelope door, critical veto lane, autonomy dial, and blackbox pattern; its 31 inline Rust tests must pass on a copy before adoption.

### Standards alignment

- Sparkplug/DDS-style presence and deadline semantics;
- LwM2M-style sleeping-device registration and queued operations where appropriate;
- OpenTelemetry-compatible trace context;
- signed update metadata and rollback;
- IEC 62443-style zone/conduit thinking for any meaningful operational deployment.

### Exit criteria

- the same intent stream produces a booked, explainable comparison across replay, simulation, shadow, and live;
- no text parsing ambiguity reaches actuation;
- device safety survives room, model, and network failure;
- policy update and rollback preserve the declared authority envelope;
- replay and live differences are attributed rather than hidden.

## Phase 5 — Compose station, bridge, and institution

### Goal

Test whether the architecture improves an institution, not only an instrument.

### Minimum composition

- one instrument/device room;
- one engineering watch station;
- one bridge or office room;
- one classroom/rehearsal room;
- one evidence/audit room.

Information ascends through increasingly interpreted projections. Authority descends through explicit objectives and constraints. Raw evidence remains addressable at every level.

### Institutional scenario

Introduce one policy change—for example, a tighter escalation budget or a new qualification requirement—and replay historical incidents. Test:

- whether predicted bottlenecks match expert judgment or ground truth;
- whether role and permission projections remain faithful;
- whether the greenhorn’s curriculum updates without rewriting history;
- whether the institution can inspect and reverse the change;
- whether different rooms can disagree without forcing global unison.

JEV orgbook/schoolhouse, agent-inbox standing roles, casting-call role assignment, AELMA vessel telemetry/watchers, vessel-room-navigator, terrain, Stitch/synoptic-sheet, and boat-agent’s fail-soft envelope are relevant building blocks. Their individual maturity does not establish compatibility; the composition itself needs the conformance record above.

### Exit criteria

- the twin reproduces a bounded historical process at a stated fidelity;
- interventions are auditable and reversible where claimed;
- room-specific projections do not leak unauthorized evidence;
- the system outperforms or clarifies a conventional workflow/twin baseline;
- the demonstration measures institutional learning rather than merely displaying multiple chat agents.

## Parallel research tracks with explicit gates

These should not block the walking skeleton.

### Operational-fiction ablation

Run fixed-state experiments across narrative frames and model families. Promote fiction into a control-plane feature only if it improves behavior without suppressing dissent or calibration.

### Two-book seam laboratory

Test sovereign room agreement under partition and repair. Do not federate the main demonstrator until retry, duplicate-effect, and disagreement semantics pass.

### Evidence-native research room

Apply claim/evidence identities to a small slice of the papers corpus. Use the known citation-collision and target-to-result cases as fixtures.

### JEPA surprise allocation

Compare against deadbands and statistical anomaly detection on the same instrument data. Require a cost-adjusted advantage and calibrated misses before adoption.

### Budgeted peek/branch rehearsal

Test whether shallow alternative futures improve action per unit compute. Keep rehearsal evidence and live authority strictly separate.

### GPU execution

Retain the event-first CPU floor. Recovered `cudaclaw` contains genuine persistent-kernel, unified-memory queue, single-GPU LWW CRDT, and NVRTC constraint-DNA work, but the archived Command ABI is inconsistent, the default build would fail, and headline latency figures are not reproduced measurements. `ptx-room` provides a useful constraint-ladder and skill-profile pattern, with its performance rung and pattern-learning field unimplemented. Reopen persistent or bounded GPU execution only on a buildable revision with real hardware results, and only when a representative multi-tenant benchmark shows a decisive advantage after transport and checkpoint costs. Do not describe single-GPU atomic/LWW coordination as distributed consensus.

## Consolidation program for the repository portfolio

### Classify rather than immediately delete

Each repository in a relevant cluster should receive one of these dispositions:

1. **Canonical reference:** current specification or implementation used by the conformance suite.
2. **Candidate:** useful implementation undergoing the same bake-off.
3. **Port:** independent implementation kept only while it passes shared fixtures.
4. **Application:** domain-specific consumer of the canonical contract.
5. **Experiment:** hypothesis with preregistered claims and retained negative results.
6. **Provenance/archive:** recovery copy, early version, or superseded implementation.
7. **Intent marker:** README/design seed not cited as an implementation.

### Suggested convergence points

- one room/event/port contract;
- one evidence mint with independent ports;
- one device-wire family with standard external mappings;
- one twin conformance record;
- one policy-deck/escalation specification;
- one semantic profile registry rather than a permanent universal embedding;
- one timed-control/MIDI collection with modules instead of effect-per-repository sprawl;
- one atlas that records evidence level, conformance status, and supersession.

### Portfolio governance

A new primitive repository should answer:

- Which existing candidate fails the required fixture?
- Why can the idea not be an experiment or module in an existing repository?
- Which canonical contract does it implement?
- What negative result would cause it to be retired?
- What older repository does it supersede or explicitly preserve as provenance?

## Go/no-go table

| Stage | Go signal | No-go or redirect signal |
|---|---|---|
| Contract | Independent implementations pass lifecycle and replay fixtures | Hidden runtime state prevents equivalent behavior |
| Walking skeleton | Deterministic replay and two evidence-equivalent ports work | Demo depends on narrative or model improvisation for basic truth |
| Attention descent | Total cost falls while quality, legibility, and stop behavior hold | Savings are offset by audit, error, or revocation cost |
| Device twin | Replay/sim/shadow/live differences are explainable; fallback is safe | Sim success is presented as live proof or timing is unbounded |
| Institution | Historical/process fidelity and intervention audit are demonstrated | Only believable role-play with no process validity |
| JEPA | Beats simple baselines at equal total cost | Surprise does not track consequential events |
| Federation | Agreement survives partition, retry, and repair | Correctness requires an undeclared global owner |
| GPU | Buildable ABI plus real-hardware, representative multi-tenant benchmark wins after all overheads | Snapshot does not build, results are host mocks/targets, or transport/checkpoint cost and tenant interference erase gains |

## First ten concrete deliverables

1. Cross-repository vocabulary and evidence-status registry.
2. Versioned room/event/port schemas with examples.
3. Golden fixtures for lifecycle, cursors, action adjudication, and mode.
4. Delay/loss/duplicate/crash/revocation fault harness.
5. Two independent receiver implementations and a replay client.
6. Missing Heartbeat scripted baseline.
7. Expert/greenhorn/watchman scenario and teaching traces.
8. Descent-curve and revocation-harness report, including negative results.
9. Twin conformance record plus a narrow authenticated device→room gateway and optional shadow-device adapter.
10. Conventional-stack comparison and updated atlas/conformance dashboard.

## What not to build during this program

- a new general agent orchestration framework;
- a new ledger before the existing candidates complete adversarial evaluation;
- a universal vector memory or fixed embedding law;
- a 3D renderer as proof of architectural validity;
- a general JEPA dependency;
- a persistent GPU floor before benchmark gates;
- a global ontology or global clock for every room;
- another large generated paper corpus without evidence identities;
- separate new repositories for each missing method in the demonstrator.

## Final decision rule

The program is succeeding if each incident leaves the environment more capable **and** more understandable: fewer repeated calls, clearer evidence, faster newcomer competence, explicit authority, and reliable stopping.

If it merely produces more autonomous activity, more repositories, or more compelling room prose, it is not compiling attention capital. It is accumulating operational debt.
