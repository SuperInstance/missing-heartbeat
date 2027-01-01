# Research and Brainstorming: From Room Ideas to Testable Attention Capital

## Purpose

This is a research portfolio, not a feature wishlist. Ideas are selected for their ability to answer a consequential question with a small experiment, reuse existing SuperInstance work, and produce a useful negative result if the hypothesis fails.

The central question is:

> Can an inhabited room convert expensive attention into durable competence while remaining legible, correctable, and interruptible?

A useful experiment should change at least one of four quantities:

- **Cost:** tokens, external calls, bandwidth, compute, or operator time.
- **Competence:** successful action, calibration, transfer, recovery, or teaching.
- **Legibility:** provenance, newcomer understanding, replay, or auditability.
- **Control:** explicit authority, revocation latency, blast radius, or safe fallback.

Improving one while silently damaging another is not sufficient.

## Priority summary

| Priority | Proposal | Main question | Existing work to build on |
|---|---|---|---|
| P0 | Attention-descent benchmark | Does repeated experience actually become cheaper without degrading control? | plato-vessel-core, AELMA watchers, Pincher, Saddle, JEV Quilt, Stitch |
| P0 | Port and room conformance suite | Can different receivers and implementations preserve the same room relations? | tick protocol, plato-serialize, quilt-rust golden vectors, Stitch parity fixtures, terrain |
| P0 | Perceived-present and revocation harness | Can delayed operators act safely and stop delegated behavior? | PLATO/Empire lessons, policy decks, boat-agent envelope, vessel/device work |
| P1 | Evidence-native resident memory | Can an NPC optimize answers by relationship without controlling evidence? | Exocortex, JEV books, Stitch ledgers, semantic triple-keying |
| P1 | Twin conformance record | Can the same intents run against replay, simulation, and live devices with explicit differences? | whole-house sim/real seam, AELMA TwinCore, boat-agent, ESP32 work |
| P1 | First-class escalation record | How does a cheap decision wake a larger mind without hiding cost or authority? | whole-house dice, JEV decisions, purse concepts |
| P1 | Greenhorn competence loop | Can observation and rehearsal become measured, portable capability? | character-build, schoolhouse/attestation work |
| P2 | Operational-fiction control plane | When does framing improve action, and when does it distort it? | seed4, character/room rendering work |
| P2 | Two-book seam laboratory | Can sovereign rooms share agreement without a hidden global database? | paper 04, Quilt ledger/journal, Stitch-like records |
| P2 | Evidence-native research rooms | Can generated research avoid target-to-result and citation drift? | superinstance-papers and its self-audits |
| P3 | Surprise-gated JEPA attention | Does prediction error allocate expensive attention better than thresholds alone? | quilt-jepa, Grand Pattern, JEV predictor slot |
| P3 | Budgeted branch/peek rehearsal | Is simulating several futures worth its compute before realization? | peek-paradigm paper, replay and rehearsal modes |

P0 means “test before expanding the architecture,” not “already ready for production.”

## 1. Attention-descent benchmark and incident compiler

### Hypothesis

A recurring operational incident can descend from expert deliberation into a small policy with a net reduction in total cost, while maintaining action quality and a bounded revocation horizon.

### Why this is the keystone

Many repositories separately contain parts of the idea: reflex matching, deterministic watchers, learned abilities, frozen configurations, ledgers, replayable books, decision cells, and device deadbands. A concrete bootstrap is now visible: AELMA can generate telemetry and fire a watcher; the navigator can preempt attention to a room; Stitch can book the firing as an effect; and a synoptic sheet can expose the resulting state. Those joins are hypotheses, not existing integration. A single benchmark would test whether the components form a coherent economic system rather than a collection of mechanisms.

### Minimal scenario

Use a simulated environmental sensor or vessel instrument with a repeatable fault:

1. A sensor stops reporting while its room body remains present.
2. The watchman distinguishes disconnection, dormancy, stale data, and actual safe conditions.
3. An expert resolves the first incidents through observation and deliberation.
4. The system captures traces and proposes a procedure.
5. Later operators run the procedure in shadow mode.
6. A bounded deck receives limited authority.
7. Fault variants force escalation and revision.

Add an optional physical ESP32 only after the simulated loop is meaningful.

### What to record

```text
Incident
  observations + timestamps + perceived-present estimates
  operator role and competence
  deliberation calls, tokens, and latency
  proposed and authorized actions
  outcomes and counterfactual rehearsals
  procedure/deck versions
  revocations and their effective times
  evidence links and later review
```

### Metrics

- tokens and outside calls per incident by repetition number;
- wall-clock time to competent resolution;
- percentage of incidents handled at each runtime tier;
- unsafe or inappropriate action rate;
- false escalation and missed escalation rates;
- time and residual actions after revocation;
- newcomer time to first competent action;
- audit time and provenance coverage;
- policy performance under paraphrased room descriptions and changed models.

### Kill or redirect criteria

- The policy saves tokens but increases unsafe action or review cost enough to erase net benefit.
- Operators cannot explain what the deck will do or stop it within its stated bound.
- The rule works only with one exact prompt or one model.
- The trace cannot be replayed faithfully enough to diagnose changes.
- The generalization does not transfer to even modest fault variations.

A negative result would still reveal whether the obstacle is representation, memory, adjudication, or policy learning.

## 2. Port and room conformance suite

### Hypothesis

“The relation ports” can become an enforceable engineering property: independent implementations and receivers can preserve a specified room protocol without sharing a language, renderer, or internal representation.

### Scope

Start with a deliberately small contract:

- stable room, object, operator, and event identities;
- observation cursor and heartbeat behavior;
- explicit event kinds and lifecycle;
- action proposal, acceptance, refusal, and completion;
- mode: live, shadow, replay, or rehearsal;
- evidence references and expansion requests;
- schema/version negotiation;
- reconnection and idempotency behavior.

Do not begin with embeddings, 3D, or a universal ontology.

### Conformance receivers

1. A full JSON/text client.
2. A compact binary or tile client.
3. A tiny scripted operator.
4. An LLM client with a limited token budget.
5. A replay client reconstructing a past session.

### Test matrix

- golden event fixtures in at least three implementations;
- delayed, duplicated, reordered, and missing messages;
- cursor gaps and evidence expansion;
- unknown schema versions and capabilities;
- refusal and partial completion;
- crash before and after acknowledgement;
- unauthorized mode transitions;
- equivalent replay across receivers.

### Existing evidence to reuse

The whole-house tick and send/receive protocols provide candidate semantics. `plato-serialize` supplies compact-device experience. `quilt-rust` supplies golden-vector and crash-contract patterns. JEV supplies exact-identity discipline. Stitch contributes 174 passing Python tests and fixed Python↔Rust hash vectors; the next experiment must expand that narrow parity into full-sequence behavior rather than inherit the headline. Terrain’s 255 passing tests make it a useful second projection target, while `ptx-room` supplies a transferable acceptance-ladder pattern whose own performance rung remains unimplemented.

### Kill or redirect criteria

- The contract cannot be expressed without implementation-specific hidden state.
- Compact clients cannot recover omitted evidence.
- Different implementations disagree on lifecycle or replay despite passing superficial serialization tests.
- The protocol requires every receiver to understand every room-specific concept.

A successful suite would become the consolidation point for many overlapping room runtimes.

## 3. Perceived-present and revocation harness

### Hypothesis

Making observation age, estimated present, prediction, and revocation explicit will reduce unsafe delayed action more effectively than simply giving the operator more context.

### Room state versus operator state

For every consequential operator view, maintain:

```text
authoritative_event_time
observation_time
receipt_time
source_sequence_or_cursor
estimated_present + confidence
predicted_next + validity horizon
action_deadline
```

For every delegated policy, maintain:

```text
execution_location
authority_envelope
activation_conditions
maximum_action_burst
in-flight work
suspension_owner
effective_revocation_deadline
safe_fallback
```

### Experiment

Run identical incidents under controlled latency, packet loss, temporary disconnection, and server-side deck execution. Compare:

1. raw room context;
2. timestamps only;
3. explicit perceived-present estimates;
4. perceived present plus predictive expiry and revocation display.

Measure stale-state actions, unnecessary escalation, calibration, time to stop, and actions completed after stop was requested.

### Why it matters

Execution locality is not the same as control locality. A server-side deck may act closer to authoritative time yet be harder for the operator to interrupt. That tradeoff should be tested, not hidden behind “fast” and “slow” automation labels. `boat-agent` supplies a concrete comparison pattern: a critical preemption lane, human/watchdog rejection at one actuation-envelope door, and a hash-chained blackbox. Its 31 inline Rust tests remain unrun locally, so the experiment should first verify those mechanisms on a copy and then measure their revocation behavior under delay.

### Kill or redirect criteria

- Additional temporal fields do not improve decisions or merely increase prompt cost.
- Operators follow predictions after their validity horizon.
- Revocation cannot be bounded because downstream actions are not represented.
- A safe fallback cannot be defined for the scenario.

## 4. Evidence-native resident memory

### Hypothesis

A resident NPC can become faster and more relationship-aware while preserving equal access to authoritative evidence and the ability to correct derived memories.

### Architecture

Separate four planes:

1. **Evidence:** append-only attributed events and source records.
2. **State:** exact current objects, roles, commitments, and lifecycle.
3. **Derived memory:** episodes, summaries, embeddings, predictions, and relationship cursors.
4. **Answer policy:** disclosure, role, language, verbosity, and teaching strategy.

The NPC controls answer policy and may optimize derived memory. It does not own evidence admission or deletion.

### Relationship cursor

For each operator relationship, store a scoped cursor containing:

- last shared acknowledged event;
- unresolved commitments and questions;
- demonstrated competences;
- preferred projection and compression;
- correction history;
- confidence and expiry for inferred preferences;
- disclosure constraints.

A relationship cursor is not a psychological profile. It is operational continuity that can be inspected and corrected.

### Experiment

Compare three NPCs over the same event history:

- full-history prompting;
- generic vector retrieval;
- evidence-linked relationship cursor plus indexes.

Measure answer latency, tokens, factual accuracy, provenance coverage, correction propagation, and whether equally authorized operators receive contradictory accounts of material facts.

### Security requirement

Similarity is testimony, not identity. Cache keys and judgments should retain content, encoder/model, and judge/version identities. Prompt-injection examples must be tested against semantic caches and recall paths.

### Kill or redirect criteria

- Relationship optimization changes what evidence the NPC is willing to reveal without an explicit disclosure rule.
- Corrections fail to invalidate derived summaries.
- Retrieval savings are offset by provenance reconstruction.
- The NPC hides room blindness or represents missing data as “nothing happened.”

## 5. Twin conformance record

### Hypothesis

A twin becomes useful when replay, simulation, shadow, and live execution can be compared through the same intent and observation contract, with differences explicitly booked.

### Proposed record

```text
TWIN_RUN
  twin_id + contract_version
  far_side: replay | simulated | shadow | live
  initial_state_hash or evidence_cursor
  intent_stream_hash
  observation_stream_hash
  action_authority
  generator/model/device versions
  expected_equivalence_class
  observed_differences
  divergence_adjudication
```

Equivalence need not mean byte equality. A physics simulation may use tolerances; identity, authorization, and lifecycle may require exact agreement. The contract must state which differences are meaningful.

### Experiment

Run one procedure against:

1. recorded replay;
2. simulated instrument;
3. shadow physical device with actuation inhibited;
4. live physical device under bounded authority.

Compare outputs and identify whether divergence comes from transport, timing, model, sensing, or physical reality. AELMA’s simulator/TwinCore is the strongest tested starting telemetry source, terrain can supply a shadow renderer, and boat-agent’s envelope/blackbox design is the candidate live-authority gate. None of these joins should be treated as already compatible.

### Authority rule

Transport may be symmetric. Authority may not. A room must know which far side can mint real effects. A simulated success is evidence about a model, never a live completion receipt.

### Kill or redirect criteria

- No meaningful equivalence class can be defined.
- The comparison harness costs more than the operational value of the twin.
- Replay cannot reproduce the decision-relevant observations.
- Live and rehearsal state can contaminate one another.

## 6. First-class escalation record

### Hypothesis

Escalation from reflex to deliberation should be an explicit world event with its own authority, budget, and timing contract, not a side effect hidden inside a decision option.

### Proposed record

```text
ESCALATION
  trigger: prediction_error | low_confidence | deadline | novelty | policy | request
  originating_decision + evidence
  from_tier → to_tier
  requested_capability
  purse/budget_charge
  response_deadline
  interim_safe_policy
  acceptance/refusal
  resolution + return_condition
```

### Experiment

Compare threshold-only escalation, embedding confidence, prediction error, and a combined policy on repeated incidents. Measure cost, missed escalation, false escalation, response latency, and whether an action remains safely bounded while help is unavailable.

### Why this is architectural

The escalation face joins decision, routing, budget, and governance. Leaving it implicit creates a backdoor through which a small model can wake unlimited expensive reasoning or extend its own authority.

### Kill or redirect criteria

- Escalation cannot be given a bounded interim behavior.
- The larger mind receives no better outcome per unit cost.
- A single global policy performs no worse across all tested room types.
- Escalation provenance cannot be reconstructed from existing decision and ledger records.

## 7. Greenhorn competence loop

### Hypothesis

Observation, questioning, rehearsal, supervised action, and bounded delegation can produce faster and safer onboarding than a larger static room prompt.

### Competence ladder

```text
orient → describe → predict → rehearse → assist
→ act under supervision → act within envelope → teach
```

Each step has an observable test. “Read the help file” is not competence. A greenhorn should demonstrate prediction, appropriate help-seeking, safe refusal, and recovery.

### Experiment

Use two operator populations with different base models and no prior room-specific prompt. Compare:

- static manual;
- interactive help NPC;
- demonstration plus replay;
- rehearsal plus supervised graduated authority.

Measure time to first competent action, unsafe actions, help calls, token cost, transfer to a fault variant, and retention after disconnect.

### Portable competence record

A qualification should identify the room semantics and procedure version, evidence of performance, scope, expiry, and revocation. It should not be an unbounded claim that an agent is generally “expert.”

### Kill or redirect criteria

- Teaching improves only room-specific mimicry, not transfer or safety.
- Qualification grants authority faster than operators can reliably exercise it.
- The curriculum depends on one model family’s wording.
- Expert operators cannot inspect or correct the teaching path.

## 8. Operational-fiction control plane

### Hypothesis

Narrative and sensory framing can act as a reusable behavioral prior, but only if it is an explicit, measurable mode rather than unexplained prose.

### Experimental design

Hold canonical state, legal actions, and information content fixed. Vary frames such as:

- ranch dog versus alpha-wolf team framing;
- calm watch versus red alert;
- workshop versus bridge;
- expert colleague versus instructor;
- sparse operational language versus dramatic narrative.

Include multiple model families and paraphrases. Measure attention allocation, action choice, latency, dissent, help requests, calibration, and unsafe compliance.

### Explicit mode contract

A mode such as `red_alert` should declare:

- narrative and audiovisual projection;
- telemetry and verbosity policy;
- available and preferred procedures;
- deadlines and escalation policy;
- communication channels and interruption rules;
- authority changes, if any;
- exit condition and evidence.

Narrative must not be the sole carrier of a safety-critical authority change.

### Kill or redirect criteria

- Effects are inconsistent or smaller than prompt cost.
- Framing improves speed by suppressing justified dissent.
- Operators continue acting under a stale fiction after contradictory evidence.
- Safety behavior varies materially across models in unacceptable ways.

## 9. Two-book seam laboratory

### Hypothesis

Two sovereign rooms can maintain useful shared agreement through matched sends and receives without a hidden global state owner.

### Experiment

Implement a small seam with independent append-only books on both sides. Test:

- ordinary send/receive matching;
- refusal and partial acceptance;
- retries and duplicate delivery;
- delayed and reordered messages;
- partition and reconnection;
- contradictory local observations;
- repair, supersession, and retraction;
- replay from either side.

Shared state is the agreement that can be demonstrated between records, not a third magically synchronized object.

### Metrics

Agreement latency, duplicate rate, unresolved seam items, recovery time, audit completeness, and the number of cases requiring manual intervention.

### Kill or redirect criteria

- Correctness requires a global ordering service the design claimed to avoid.
- Disagreement cannot be represented without destructive rewriting.
- Retry semantics create duplicate real-world effects.
- Identity and authentication cannot be made strong enough for the intended authority.

## 10. Evidence-native research rooms

### Hypothesis

The same room architecture can improve the SuperInstance research process itself by making claims, evidence, reviews, and generated derivatives addressable objects.

### Mechanism

Each research claim has a stable identity and state:

```text
hypothesis | preregistered | running | supported | refuted
mixed | superseded | retracted | unverifiable
```

Every quantitative claim links to a run, dataset, receipt, or explicit external source. Generated summaries preserve claim identifiers and cannot strengthen evidence state. Numbering collisions become impossible because display titles are not identities.

### First application

Apply the mechanism to a small slice of `superinstance-papers`, including the known target-to-result laundering example and the root-paper numbering collision. Test whether dependent claims are automatically marked when a premise is challenged.

### Metrics

- unsupported quantitative claims detected;
- dependent documents marked after retraction;
- time to reconstruct the evidence behind a claim;
- reviewer agreement;
- preservation of negative results in later syntheses.

### Kill or redirect criteria

- Evidence markup costs more than the research value it preserves.
- Authors routinely bypass the claim graph.
- Automated evidence states become false authority rather than navigational aids.

## 11. Surprise-gated JEPA attention

### Hypothesis

A learned predictive model can allocate deliberation better than fixed thresholds by identifying meaningful surprise and forecasting which situations will need attention.

### Why P3 rather than P0

The existing quilt-jepa experiment is valuable precisely because it records negative results. In the locally reproduced run, three of six claims passed; learning, anomaly-surprise, and zero-self-repair claims did not. Its sealed chain tip was reproduced byte-exactly on a copy, strengthening the determinism result while the copy intentionally broke the mtime-bound receipt check. This is a verified surprise/determinism substrate, not a working anomaly detector or a foundation for room authority. AELMA’s simpler statistical predictor belongs in the baseline set and must not be relabeled neural JEPA.

### Experiment

Begin with one simulated room and a simple predictor. Compare:

- periodic polling;
- fixed deadbands;
- statistical anomaly detection;
- learned latent prediction error;
- hybrid deadband plus learned surprise.

Measure event cost, missed incidents, false alarms, external deliberation calls, and behavior under regime shift. Keep a non-learned fallback and require calibrated uncertainty.

### Kill or redirect criteria

- The learned model cannot beat statistical baselines at equal cost.
- Surprise is high for irrelevant novelty and low for consequential faults.
- Prediction errors cannot be explained well enough for operators.
- Training and maintenance cost exceed saved attention.

## 12. Budgeted branch/peek rehearsal

### Hypothesis

Generating several shallow candidate futures and expanding only the most decision-relevant branches can outperform either no rehearsal or exhaustive simulation.

### Experiment

For a bounded incident, generate branches with explicit probability and value estimates. Spend compute only when additional realization changes the expected action. Compare action quality and cost against:

1. no rehearsal;
2. one full rehearsal;
3. fixed-width branch search;
4. value-gated branch expansion.

Record why branches were created, expanded, discarded, or selected. Rehearsal branches must not mint live evidence or authority.

### Kill or redirect criteria

- Branch value estimates do not correlate with improved action.
- Speculative branches leak into operator beliefs as facts.
- Branch generation costs more than full simple simulation.
- Replay cannot explain the selected action.

## Cross-cutting measurement dashboard

Every experiment should report a common minimum set of measures:

| Dimension | Measures |
|---|---|
| Attention | tokens, outside calls, operator minutes, deliberation frequency |
| Runtime | CPU/GPU/device time, bandwidth, p50/p95 latency |
| Competence | success, recovery, transfer, calibration, false/missed escalation |
| Evidence | source coverage, replay fidelity, correction propagation |
| Learning | descent curve, retention, policy drift, teaching cost |
| Legibility | newcomer comprehension, audit time, explanation fidelity |
| Control | unauthorized actions, blast radius, revocation horizon, fallback success |
| Robustness | model substitution, paraphrase, latency, partition, sensor faults |
| Governance | budget gaming, disputes, appeals, role and authority clarity |

Absolute numbers matter, but the shape across repetitions matters more. A system that is impressive on the first incident and unchanged on the hundredth is not compiling attention.

## Ideas explicitly not recommended as the next move

- **Another generic agent orchestration framework.** The differentiator is the persistent environment and its ability to accumulate competence, not another graph of model calls.
- **A new universal ledger before selecting among existing candidates.** The program already has multiple ledgers and books; run conformance and crash tests first.
- **Persistent GPU kernels as a prerequisite.** Recovered `cudaclaw` proves that serious persistent-kernel and NVRTC work exists, but its archived ABI is inconsistent and its GPU performance claims are unmeasured here. `ptx-room` likewise has a real gate ladder with a stub performance rung. Keep event-first execution and bounded epochs until a buildable revision wins representative hardware benchmarks after all overheads.
- **A universal vector memory.** Similarity is useful for testimony and retrieval, not identity, authorization, or evidence.
- **A full 3D world or metaverse client.** Rendering should demonstrate a port contract after the operational loop works.
- **A general JEPA room intelligence dependency.** Prove a prediction advantage on one room first.
- **A single global room ontology.** Local semantics and negotiated ports are the point.
- **More generated papers without evidence identities.** The existing corpus already demonstrates the cost of uncontrolled derivative generation.
- **Autonomy measured by uptime or action count.** Measure competent, authorized outcomes and the ability to stop.

## The most promising combined research question

The strongest near-term program is not any one idea above. It is the combination:

> A greenhorn enters a delayed, partially observed room; a resident NPC teaches from evidence; the operator rehearses a response; a bounded deck handles the next repetition; prediction error triggers explicit escalation; the entire descent is replayable and revocable across two different receiver ports.

That single scenario tests the room, session, port, memory, teaching, prediction, delegation, and governance ideas together. It also supplies a concrete answer to whether the work is genuinely different from conventional agent orchestration and digital twins.
