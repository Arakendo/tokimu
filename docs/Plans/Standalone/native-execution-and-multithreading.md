# Native Execution and Multithreading

## Status

MVP 0 complete as of 2026-08-25. Ownership is accepted by ADR-0006, and the MVP
1 start gate is satisfied but not yet started. Measured parallel benefit and
public API shape remain unproven; current measurements do not justify starting
MVP 2.

## Purpose

Prove that Tokimu can execute independent work sequentially or in parallel
without changing domain meaning, observable commit requirements, capability
ownership, or native/WASM architecture.

This is an execution-policy plan, not a requirement to make every subsystem or
simulation system multithreaded.

The governing boundary is:

> Capabilities describe dependency. Tokimu execution policy exploits
> independence. Platforms provide mechanisms.

```text
domain-owned deterministic work
              |
              v
Tokimu-owned dependency and execution policy
              |
              v
runtime orchestration and global budget
              |
              v
engine-owned execution-mechanism contract
              ^
              |
platform implementation supplied at application composition
              |
              v
validated results and ordered commit
```

## Motivation And Evidence

Tokimu already has independent or potentially independent workloads:

- presentation geometry and tessellation;
- SVG and font-outline conversion;
- raster image decoding and asset transformation;
- corpus cases and artifact generation;
- future physics island computation;
- future network packet decoding.

The current schedule and system registry also provide useful constraints:

- phases and dependency ordering are Tokimu-owned;
- systems currently receive exclusive `&mut World`;
- deterministic sequential behavior is the baseline;
- target behavior must remain coherent across native and WASM.

The plan should exploit independent pure or read-only transformations before
attempting concurrent world mutation.

## Goals

- Preserve identical semantic inputs, results, diagnostics, and required commit
  order across sequential and parallel mechanisms.
- Establish one application-wide owner for worker and queue budgets.
- Keep domain/provider APIs independent of threads, Rayon, async runtimes, and
  browser worker objects.
- Make sequential execution easy to test, debug, and select explicitly.
- Measure whether parallel execution pays for its scheduling, allocation,
  transfer, and merge costs.
- Surface task identity, queueing, execution, merge, and failure diagnostics.
- Preserve native/WASM semantic parity.

## Non-Goals

- Parallel mutation of `World`.
- Replacing `Schedule`, phases, or the existing system dependency model.
- Making every `System` implement `Send` or `Sync`.
- Selecting Rayon or another executor library before measurement.
- Promising parallel speedup.
- Introducing a general async I/O runtime.
- Implementing Web Workers in the first native proof.
- Exposing platform-native threads, workers, locks, or futures in capability
  contracts.
- Creating a separate optional execution capability crate.

## Ownership And Dependency Boundaries

### `tokimu-core`

May own small engine-neutral execution semantics once a real caller proves each
one. Candidate meanings include stable work identity, dependency/readiness,
commit ordering, affinity requirements, budget requests, and diagnostic
classification.

It must not own thread creation, a pool implementation, browser workers, or an
external executor dependency.

### `tokimu-runtime`

Owns application-wide coordination, configured budgets, dispatch, joining,
draining, ordered commit, lifecycle, and execution diagnostics.

The first implementation may remain runtime-internal. A public executor trait
is not required for the first proof.

### `tokimu-platform`

Owns target-specific mechanisms and capability discovery. The first native
mechanism may use scoped standard-library threads, a small retained pool, or a
measured external implementation. WASM remains sequential until worker
requirements are deliberately designed.

The platform crate implements an engine-owned mechanism contract and is composed
with the runtime by the application or facade. `tokimu-runtime` must not acquire
a dependency on `tokimu-platform`.

### Domains And Providers

Own deterministic transformations, work granularity, validation, and domain-
specific merge/commit behavior. They may describe demand but do not allocate
the application's worker budget.

Renderer backends continue to own GPU synchronization and submission. An
external backend's unavoidable internal threading must be isolated and
diagnosed rather than promoted into Tokimu's semantic contract.

## Execution Invariants

1. The sequential and parallel paths consume the same domain work description.
2. A supported workload remains correct when configured for one worker.
3. Work does not gain ambient mutable access merely because it is dispatched.
4. Result association uses stable work identity, not completion order.
5. Observable commit order is explicit where semantics require it.
6. A failed work item produces structured diagnostics tied to its identity and
   stage.
7. Shutdown drains or cancels according to a documented boundary; it does not
   silently abandon stateful commits.
8. Domains do not create uncoordinated ambient pools.
9. Performance measurements are observations, not API guarantees.
10. Unsupported target parallelism selects or reports sequential execution
    explicitly; it does not change semantic results.

## First Workload

The first workload is a bounded batch of deterministic seeded vector paths
lowered through the existing general-fill tessellator. The
presentation-geometry corpus already supplies:

- immutable `(seed, index)` inputs;
- deterministic case identity;
- owned reports and diagnostics;
- mesh validation and stable structural-fingerprint machinery;
- a maximum generated batch of 1,000 cases; and
- 130 reviewed heterogeneous cases for confirmation after the uniform batch is
  understood.

MVP 0 must refine this into an in-memory work result containing the work
identity, semantic outcome, ordered diagnostics, and structural mesh
fingerprint. That result is corpus-private evidence, not a public execution
contract.

Initial measurement classes are:

| Class | Batch | Purpose |
| --- | ---: | --- |
| Small | 8 seeded cases | Expose fixed coordination and merge overhead |
| Medium | 128 seeded cases | Exercise ordinary batching and granularity |
| Large | 1,000 seeded cases | Bound sustained work and allocation pressure |

The reviewed 130-case catalog is a semantic confirmation set, not the primary
timing batch. Artifact file generation is excluded from tessellation timing and
measured separately if retained, because filesystem behavior is not part of the
workload being parallelized.

The workload record must include:

- input and output ownership;
- independence boundaries;
- expected batch size and granularity;
- deterministic result association and commit order;
- current sequential timing;
- allocation and copy costs;
- failure and cancellation behavior;
- native and WASM constraints.

The corpus runner is attractive for mechanism validation but is not by itself
enough to stabilize an application-facing executor API. A production
presentation or asset caller should follow before graduation.

## Delivery Model And Gate Discipline

Work is divided into MVPs so that useful deterministic batching can land before
Tokimu commits to native threads, a public executor, or browser workers. Slices
remain the reviewable implementation units inside each MVP.

A completed MVP does not automatically authorize the next one. Before starting
a later MVP, record its start-gate evidence in this plan or its linked
Architectural Review. If the gate is not satisfied, park the later MVP without
weakening the completed result.

Performance gates are observational. A workload that does not benefit from
parallel execution is a valid result and remains on the sequential mechanism;
it is not permission to change semantics, inflate batches, or hide setup costs.

Repository evidence currently authorizes MVP 1's runtime-internal sequential
coordination experiment. It does not authorize a native worker mechanism.

| MVP | Outcome | Current gate state |
| --- | --- | --- |
| 0 | Measured deterministic batch and threadless decomposition | Complete |
| 1 | Runtime-owned sequential coordination and budget | Start gate satisfied; not started |
| 2 | One bounded native parallel mechanism | Gate not satisfied: current batch is too short |
| 3 | Second consumer and stable/internal API decision | Waiting on MVP 2 and a real caller |
| 4 | Browser worker evaluation | Waiting on browser pressure and API decision |
| 5 | Parallel simulation reopening | Unscheduled; requires a new accepted review |

## MVP 0: Measured Threadless Work Batch

### Start Gate

Satisfied as of 2026-08-25:

- [x] ADR-0006 assigns execution policy to Tokimu and mechanisms to runtime and
  platform composition.
- [x] The selected workload accepts immutable inputs and produces owned output.
- [x] Seed/index and corpus case IDs provide stable work identity.
- [x] Mesh validation, reports, diagnostics, and structural fingerprints provide
  correctness oracles.
- [x] Small, medium, and large bounded batches can be formed without inventing
  production demand.
- [x] No `World`, renderer backend, GPU submission, or mutable provider state is
  required by the selected work.

### Slice 0: Record The Baseline

- Select one bounded workload.
- Record representative small, medium, and large batches.
- Measure sequential wall time, allocation, output hashes, diagnostic order,
  and merge cost.
- Identify which results are semantic and which measurements are observational.

Acceptance:

- the workload has repeatable structural outputs;
- work independence and ordered commit requirements are written down;
- the baseline runs on native and, where currently supported, WASM.

### Slice 1: Decompose Work Without Threads

- Refactor the selected workload into bounded input-to-output work items.
- Keep execution sequential.
- Associate every result and diagnostic with stable work identity.
- Make merge/commit a separate explicit step.

Acceptance:

- output and diagnostic expectations match the pre-refactor baseline;
- work items do not borrow ambient mutable world or provider state;
- no executor abstraction is public merely to complete this slice.

### MVP 0 Completion Gate

- [x] Direct sequential and decomposed sequential execution produce identical
  per-work semantic outcomes, fingerprints, and diagnostic association.
- [x] Results merge in requested work-ID order rather than incidental completion
  order.
- [x] Small, medium, and large native baselines name build profile, setup time,
  work time, merge time, and allocation/copy observations.
- [x] A sequential WASM build or execution control proves the work description
  is target-neutral; unsupported corpus-only host behavior is isolated and
  named.
- [x] The implementation remains corpus-private and introduces no executor or
  worker abstraction into stable engine crates.

Parking is acceptable after this MVP. It leaves Tokimu with a useful,
deterministic batch-work evidence harness even if no parallel mechanism is
subsequently justified.

### MVP 0 Evidence

The corpus-private implementation uses owned `GeneratedTessellationWork`
records and owned results. The decomposed control executes work in reverse
ordinal order and merges by the requested ordinal. The ordinary `generate`
command consumes this decomposed path, while `execution-baseline` compares it
against requested-order sequential execution.

The semantic result includes per-work reports, ordered diagnostics, mesh
fingerprints, and one ordered batch fingerprint. Timing and allocation lower
bounds live in a separate observational value. Synchronous item failure is
retained as an attributed result; a missing or duplicate result makes merge
fail. Cancellation is not applicable to this synchronous MVP.

Release observation on 2026-08-25:

- target: `x86_64-pc-windows-msvc`;
- toolchain: `rustc 1.95.0 (59807616e 2026-04-14)`;
- build: Cargo `--release`, warm process, one discarded warmup and seven measured
  samples per mode, median per stage;
- worker count: one; no threads or executor;
- workload revision: MVP 0 working tree with seed 42;
- small, 8 items: direct `0.019 ms`, decomposed/reverse-completion `0.014 ms`,
  fingerprint `fnv1a64:b9d8e81e0b650dbc`;
- medium, 128 items: direct `0.261 ms`, decomposed/reverse-completion `0.253 ms`,
  fingerprint `fnv1a64:5767fb2d1a3629ce`;
- large, 1,000 items: direct `2.940 ms`, decomposed/reverse-completion `2.047 ms`,
  fingerprint `fnv1a64:dd1a0c3317600f7c`;
- every run: zero modeled input/result clones and identical ordered outcomes;
- WASM: the library passes `cargo check --target wasm32-unknown-unknown`; this is
  compilation parity, not browser timing evidence.

The measurements are observations, not performance guarantees. In particular,
the direct/decomposed timing difference is not attributed to the decomposition
because the modes run serially in one process and no alternating-order study
has been performed. The stronger immediate finding is that even the 1,000-item
batch is only a few milliseconds on this host. This workload does not currently
satisfy MVP 2's gate for a credible native worker experiment.

## MVP 1: Runtime-Owned Sequential Coordination

### Start Gate

Do not begin MVP 1 until:

- [x] MVP 0 is complete.
- [x] The direct/decomposed comparison has no unexplained semantic or diagnostic
  mismatch.
- [x] Work lifetime, result ownership, ordered merge, and failure aggregation
  are explicit without thread vocabulary.
- [x] At least one non-benchmark caller can invoke the decomposed sequential
  batch path.
- [x] The proposed coordination surface can remain runtime-internal.

### Slice 2: Add Runtime-Internal Sequential Coordination

- Add the smallest runtime-owned coordination path needed by the caller.
- Support an explicit one-worker/sequential policy.
- Define lifecycle, drain, failure aggregation, and global budget configuration
  for the bounded scope.
- Emit diagnostics identifying the selected execution mechanism and why.

Acceptance:

- identical results are produced through direct and coordinated sequential
  paths;
- zero/invalid budgets fail or normalize explicitly;
- application shutdown leaves no queued work or hidden worker state.

### MVP 1 Completion Gate

- [ ] Direct and runtime-coordinated one-worker execution are semantically
  identical.
- [ ] The runtime owns one explicit application budget and lifecycle boundary.
- [ ] Drain, shutdown, invalid-budget, and deterministic injected-failure tests
  pass.
- [ ] Diagnostics explain selected mechanism, queue/merge stages, and work
  identity without exposing platform objects.
- [ ] No public executor trait or dependency has been admitted.

## MVP 2: Bounded Native Parallel Execution

### Start Gate

Do not begin MVP 2 merely because MVP 1 exists. Require:

- [ ] MVP 1 is complete and its sequential mechanism remains first-class.
- [ ] Medium or large measurements show enough work outside setup and merge to
  make a native parallel experiment credible.
- [ ] Scoped threads, a retained pool, and any external executor candidate have
  been compared against the measured workload rather than by API preference.
- [ ] The application-wide maximum worker budget and nested-pool prohibition are
  testable.
- [ ] Platform composition can supply a mechanism without adding a
  `tokimu-runtime -> tokimu-platform` dependency.
- [ ] Failure, cancellation, shutdown, and main-thread commit boundaries are
  specified before workers are introduced.

### Slice 3: Add One Native Parallel Mechanism

- Compare scoped threads, a retained pool, and an external executor only against
  the selected workload's measured needs.
- Implement one native mechanism behind the runtime/platform boundary.
- Preserve stable result association and ordered commit.
- Prevent nested domain pools and cap total workers at the application budget.

Acceptance:

- sequential and parallel structural outputs are identical;
- diagnostics remain deterministically associated even if completion order
  differs;
- repeated startup/shutdown is clean;
- small workloads may select sequential execution when parallel overhead loses;
- measurement demonstrates where the parallel path helps or hurts.

### Slice 4: Exercise Failure, Cancellation, And Affinity

- Inject work-item failures at deterministic identities.
- Define cancellation boundaries for queued, computing, completed, and
  committing work.
- Prove main-thread-only commit or submission where the selected workload needs
  it.
- Surface queue depth, active workers, completed work, failures, and merge time.

Acceptance:

- partial failure cannot silently commit incomplete state;
- shutdown and cancellation behavior is deterministic at semantic boundaries;
- platform affinity is expressed without exposing native thread handles.

### MVP 2 Completion Gate

- [ ] One-worker and multi-worker executions have identical structural outputs,
  work-associated diagnostics, failure sets, and ordered commit results.
- [ ] Repeated initialization, drain, shutdown, and deterministic failure
  injection complete without abandoned work or hidden pools.
- [ ] Worker count never exceeds the application budget, including when more
  than one batch is queued.
- [ ] Measurements identify batch sizes where parallel execution helps, loses,
  or is indistinguishable from sequential execution.
- [ ] The normal WASM path still selects sequential execution explicitly.
- [ ] No claim of parallel `World` mutation has been introduced.

Parking is required if the bounded workload does not demonstrate material
parallel value. The sequential coordinator may remain useful independently.

## MVP 3: Second Consumer And Admission Review

### Start Gate

Do not generalize the first mechanism until:

- [ ] MVP 2 is complete with retained sequential fallback.
- [ ] A second real consumer from a different domain boundary has an observed
  bounded-work need; a speculative future caller does not count.
- [ ] The second consumer can use owned/read-only work followed by explicit
  commit and does not require parallel world mutation.
- [ ] Both consumers can share the application-wide budget without domain-owned
  pools.
- [ ] Any common vocabulary can be stated without tessellation, SVG, font, CGM,
  image, or other first-caller terms.

### Slice 5: Add A Second Independent Consumer

- Apply the same internal execution policy to a second production or tool
  workload from a different domain boundary.
- Reuse only the parts genuinely shared by both callers.
- Record any domain-specific behavior that must not enter the common contract.

Acceptance:

- the second consumer does not require domain terms in the common execution
  model;
- application-wide budgeting coordinates both consumers;
- the common surface is smaller or clearer after the second use, not merely
  more generic.

### Slice 6: Decide Public API And Crate Placement

- Review whether any execution types belong in `tokimu-core`.
- Review which orchestration surface, if any, should become public from
  `tokimu-runtime`.
- Decide whether the native mechanism remains internal to `tokimu-platform`.
- Update the primitive ledger only for meanings proven irreducible by callers.

Acceptance:

- one Architectural Review cycle records the resulting API and ownership
  evidence;
- every public type has at least one non-test caller and focused tests;
- no external executor or platform-native type leaks through public domain APIs.

### MVP 3 Completion Gate

- [ ] Two independent consumers use the same smaller runtime-owned policy and
  budget semantics.
- [ ] An Architectural Review compares keeping the surface internal with every
  proposed stable API shape.
- [ ] Each admitted public type has a non-test caller, focused conformance tests,
  and an explicit owner.
- [ ] The SDD, ADR-0006, primitive ledger, and plan agree with the selected
  stable or internal disposition.
- [ ] Executor implementation types remain replaceable and absent from domain
  contracts.

## MVP 4: Browser Worker Evaluation

### Start Gate

Browser workers are a separate target experiment, not the automatic WASM form
of MVP 2. Do not begin until:

- [ ] MVP 3 has decided the provider-neutral execution-policy surface, or an
  Architectural Review explicitly authorizes an earlier corpus-private probe.
- [ ] A measured browser workload loses materially on the sequential path or has
  a responsiveness requirement that workers could satisfy.
- [ ] Module loading, security headers, transfer/copy cost, structured cloning,
  shared-memory availability, startup, termination, and bundling constraints
  are recorded.
- [ ] Sequential WASM remains supported as the correctness control.
- [ ] Terminal outcome observation outside the worker/page failure domain is
  available where ADR-0017 requires it.

### Slice 7: Evaluate Browser Workers Separately

- Keep the normal WASM path sequential while investigating worker support.
- Record browser security/header, module loading, transfer, shared-memory,
  startup, and bundling constraints.
- Add workers only if the same Tokimu-owned contract survives without creating a
  browser-specific runtime.

Acceptance:

- WASM remains semantically correct without workers;
- worker availability and selection are explicit diagnostics;
- browser mechanisms do not alter domain or execution-policy meaning.

### MVP 4 Completion Gate

- [ ] Worker and sequential browser paths produce identical semantic results and
  deterministically associated diagnostics.
- [ ] Worker unavailability, startup failure, task failure, and termination have
  explicit bounded outcomes.
- [ ] Transfer and startup measurements demonstrate where worker selection is
  useful rather than assumed.
- [ ] Native and browser remain mechanisms behind one Tokimu-owned policy, not
  separate runtimes.

## MVP 5: Parallel Simulation Reopening

### Start Gate

This MVP is not scheduled. It may begin only when:

- [ ] A concrete simulation workload demonstrates material need that cannot be
  satisfied by independent compute followed by ordered exclusive commit.
- [ ] A new Architectural Review is accepted for access declaration, conflict
  detection, scheduling, failure containment, and deterministic-enough commit.
- [ ] Migration and compatibility consequences for `System::run(&mut World)` are
  understood.
- [ ] Native and WASM target consequences are explicitly reviewed.

### Slice 8: Reconsider Parallel Simulation Only With New Evidence

- Do not change `System::run(&mut World)` as part of earlier slices.
- Open a new Architectural Review if real simulation pressure requires parallel
  world access.
- Require an access/dependency model, conflict diagnostics, deterministic-enough
  commit policy, and migration path before changing the system contract.

Acceptance:

- none within this plan; this slice is a guarded reopening path, not scheduled
  implementation.

## Validation

For affected slices, prefer:

- exact structural output and fingerprint comparisons;
- deterministic diagnostic identity and ordering checks;
- repeated initialization, drain, and shutdown tests;
- injected failure and cancellation tests;
- one-worker versus multi-worker equivalence;
- worker-budget and oversubscription tests;
- native/WASM compilation and sequential parity;
- observational timing across multiple workload sizes.

Performance results must name target, build profile, workload revision, worker
count, and whether setup or retained execution was measured.

## Risks

### Premature General Executor

Mitigation: keep the first coordination path internal and bounded to one proven
workload; generalize only after a second independent consumer.

### Nondeterministic Diagnostics Or Commit

Mitigation: carry stable work identity through execution and merge results in a
defined semantic order.

### Oversubscription

Mitigation: one runtime-owned application budget; domains express demand but do
not create ambient pools.

### Fine-Grained Work Costs More Than It Saves

Mitigation: measure granularity and allow explicit sequential selection and
batching.

### WASM Architecture Fork

Mitigation: preserve a sequential WASM path and keep worker mechanisms behind
the same contracts.

### Parallelism Leaks Into World Ownership

Mitigation: begin with owned input-to-output transformations and retain
exclusive world mutation until a separate review admits a safer model.

## Completion Criteria

This plan is complete for its initial scope when:

- two independent workloads use one runtime-owned execution policy;
- one sequential and one native parallel mechanism produce identical semantic
  results;
- application-wide budgets and lifecycle are tested;
- deterministic result association and required commit order are proven;
- failure, cancellation, and affinity behavior are diagnostic;
- WASM remains correct through the sequential policy;
- a review decides the smallest justified public API and crate placement;
- parallel simulation remains unchanged unless separately admitted.

## References

- `docs/ADR/ADR-0006-native-execution-policy.md`
- `docs/Architectural Reviews/AR-0002-native-execution-and-multithreading.md`
- `docs/Conversations/On Multithreading.md`
- `docs/kernel-principles.md`
- `docs/Tokimu Software Design Document.md`
- `docs/ADR/ADR-0001-engine-boundaries.md`
- `docs/ADR/ADR-0003-capability-ownership-boundary.md`
- `crates/tokimu-core/src/schedule.rs`
- `crates/tokimu-core/src/system.rs`
