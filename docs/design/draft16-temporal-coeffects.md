# PR #1030 addendum · Temporal coeffects and reactive inference

**Revised Proposal A · 30 December 2026**

These requirements amend Draft 16 for the [type-system layer](https://github.com/mech-lang/mech/pull/1030)
and the subsequent array layer. They supersede the earlier one-clause
restriction and the earlier exclusion of historical contributions.
The [language specification](type-system-draft16.md#temporal-requirements-in-kirbies)
defines §§1.6, 6.4.3, 7.6 and 9.1.1. The
[plan](draft16-implementation-plan.md) and [merge tracker](measurements/draft16-platform.md#compiler-merge-tracker)
report implementation and qualification separately.

## One inference path

1. Retain the temporal suffix with its own source range. Resolve top-level
   arrows before suffixes and range colons. Preserve named positions before
   tuple packing. Use the same normalized contract for singletons and sets.
2. Infer facts in the common checker and effect-summary iteration. Keep
   numeric payloads, units, shapes, ownership, effects and temporal evidence
   distinct. Use existing bindings, checked instances, dependency edges,
   version evidence and producer contracts. Do not specialize on samples.
3. Require a checked decision for each protected use. Verify substitutions
   and the exact input, result, version and path. Preserve evaluation and
   failure order when a result ignores an input. Keep conservative
   dependencies until the recursive worklist stabilizes.
4. Bind canonical producers through source imports, aliases, re-exports and
   decoded interfaces. Compare with the linked implementation and reject
   stale client evidence. Interfaces and graph bytecode have independent
   revision policies.
5. Complete the shared expression, call and graph emission work before
   extending lowering that would otherwise have to be duplicated. Carry
   required live checks through the existing resident coordinator. A
   missing decision must fail verification.
6. Verify the projected effects of each optimization independently.
   Inspect constant folding, activation-time computation, invariant motion,
   check reuse, invalidation, scheduling and allocation. Compare generated
   operations, memory plans, dispatch and actual execution counts. Report
   the cost of live guards separately and record unchanged results.

## §11.9.3 changes

Keep all [22 ledger entries](measurements/draft16-platform.csv) under
[C-0603](https://github.com/mech-lang/mech/issues/1032). The changes below
are cumulative. All other Draft 16 requirements still apply.

| Cases | Additional acceptance criteria |
| --- | --- |
| T01–T02 | Round-trip a single clause, a singleton set, one change bound plus freshness and two fresh producers. Test split tokens, malformed sets, conflicting bounds and duplicate identities through aliases. |
| T03–T06 | Run the [unannotated counter](../../src/engine/tests/fixtures/temporal/14-inferred-minutes.mec). Preserve inferred timing through extraction, expression selection, comprehensions and projection. Check all writers and unknown inputs. |
| T07–T08 | Bind sensors by provider and activation contracts. Exercise GPS, IMU, both and neither. A joint contract must prove each supplied observation. A union trigger alone is insufficient. |
| T09 | Accept a forwarded current fix, conversion, constant bias and current minus held GPS. Reject held-only, ignored, literal, guard-only and wrong-producer results. Include equal payloads with distinct versions. |
| T10–T13 | Preserve the relevant component's facts across aggregate packing, selection, patterns, generic substitutions and per-result checks. Include absent, empty, filtered and historical inputs. |
| T14–T17 | Exercise callback selection at compile time, at activation and on a reactive turn. Check input and output variance, failed replacement, ownership, grants and write limits independently. |
| T18–T19 | Import independently compiled value and function exports under aliases and re-export them. Distinguish two producers with identical names. Verify decoded evidence and stale or damaged interfaces. |
| T20–T21 | Exercise abort, retry, suspension and invalidation. Check the precise first failure, earlier state, committed versions, single delivery and owner recovery. |
| T22 | Run GPS/IMU, EKF and array N-body with optimization off and on across applicable source, artifact and decoded routes. Attribute actual backend placement and numeric work independently of live guards. |

For T09, let the previous position start at zero and use a one-metre
calibration bias. With current positions 10, 14 and 14 metres on three
successive versions, the expected differences are 10, 4 and 0 metres.
The corrected outputs are 11, 5 and 1 metres. A replay of an already
committed version cannot establish a new observation.

## A joint observation in T08 and T21

The [joint example](../../src/engine/tests/fixtures/temporal/15-joint-observations.mec)
uses one handler and two inputs to isolate the contract from the full
[GPS/IMU example](../../examples/draft16/gps-imu.mec). For the provider
`sensor://flight/events`, the linked declarations for `main/both` associate
`row` with `main/gps` and `accel` with `main/imu`. Registration supplies
identities. A successful read also requires permission and a current
version from that producer. The provider must attest the same mapping
when the compiled program is loaded.

| Versions supplied to one attempt | Required outcome | Published sum |
| --- | --- | --- |
| GPS 1, IMU 9 | Accept 10 + 2 | 12 |
| GPS 2, IMU 9 | Refuse the repeated IMU version | 12 |
| GPS 1, IMU 10 | Refuse the repeated GPS version | 12 |
| GPS 2 only | Refuse the missing IMU contribution | 12 |
| GPS 2, IMU 10 | Accept 11 + 2 on retry | 13 |

The current host interface uses nonzero, increasing version numbers per
committed producer. The numbers on different producers need no common
clock. Graph and module interface revisions are independent. Select the
lowest graph revision that can enforce every required obligation.

| Graph revision | Additional obligation |
| --- | --- |
| 20 | Validate a direct, unconditional observation against the current attempt. |
| 21 | Bind the provider activation to each required producer at entry. |
| 22 | Check the selected lexical use after preceding operations that may fail. |
| 23 | Validate the combined activation as well as the individual activations it schedules. |

For instance, directly passing two readings can use revision 21. Adding
them before the call can overflow and requires the ordering in revision 22.
A skipped consumer never demands a version. Suspension preserves the
ordinary value but ends the attempt. A resuming consumer must establish
a new claim. A reader that cannot enforce an obligation must refuse the
graph.

For the full flight program, test individual and combined packets from
the same stream. Start with IMU alone, before a GPS payload exists. Distinguish
an absent row from a newly supplied empty row. Keep each protected use
bound to the declared port on both the individual and combined activations.
Remove each declaration independently at compilation and at link. Change
one combined write and require the ownership conflict to remain visible.
Reject each stale member separately, then retry the same pair of uncommitted
versions. Check output rows, velocity, rate and deliveries after every turn.

## §11.9.4 Activation conformance

The [grammar and occurrence rules](specification.mec) extend Revised Proposal A.
[A01–A12](measurements/draft16-platform.csv) belong to
[#1076](https://github.com/mech-lang/mech/issues/1076) under
[#1032](https://github.com/mech-lang/mech/issues/1032). Preserve T01–T22 as
a separate gate. Each fixture uses ordinary Mech inputs and publishes the
selected state. Run the [runtime cases](../../src/runtime/tests/support/activation.rs)
on the rebuilt type-system candidate and again with the array layer.

| Case | Required observation |
| --- | --- |
| A01 Trigger grammar and stream | Keep grouping, Unicode and list, guard and annotation commas distinct. Verify operator and operand spans and incremental splits. |
| A02 A Shared observers | Compare same-turn conjunction and cross-turn pairing in both orders, including equal values. |
| A03 B Distinct alternatives | Select false, true and simultaneous arms by occurrence. Reject a missing :both and accept wildcard coverage. |
| A04 C Latest right child | Assert tags, tuple values and firing counts in all eight rows, then start the next cycle. |
| A05 D Sampled guard | Run all six orders. Evaluate the guard only on a complete triple and consume fallback pairings. |
| A06 E Typed GPS and IMU | Preserve port identities and units. Pair two positions and one acceleration. Reverse dimensions as a negative control. |
| A07 Grouped children and aliases | Check nested conjunction, rendezvous and disjunction. Preserve named and fallback labels and producer identities. |
| A08 Provenance and versions | Separate firing sources and data origins. Check joint and selected evidence, stale versions, retries and committed duplicates. |
| A09 Pending rollback | Abort replacement and consumption independently. Retry the same occurrence and verify the next cycle waits. |
| A10 Effects and retry | Reject a selected failure with zero deliveries. Retry once. Suppress intents for all other alternatives. |
| A11 Graph admission and cost | Reject stale encodings and mismatched payloads. Verify one activation, bounded storage, allocation and guard counts. |
| A12 Full qualification | Compare source, artifact and decoded routes, optimization settings, executors, standalone lowering, suspension, recovery and the array replay. |

For [C](../../src/engine/tests/fixtures/activation/c-latest.mec) start each
row empty. Braces denote one admitted batch. The right side holds one
complete value and never reconstructs a tag from later live readings.
Restoring a journal preserves the last committed selection and the
version watermark for each port. After a committed pairing, restoring
again must leave the consumed slots empty. An explicitly repeated
version fails admission before the observer fires. An unversioned
packet can still enter a branch without a protected use. It cannot
establish current evidence at a protected call.

| Arrivals | Emitted value | Firings | Committed result |
| --- | --- | ---: | ---: |
| a(2) → b(3) → c(10) | `(10, :b(3))` | 1 | 30 |
| b(3) → a(2) → c(10) | `(10, :a(2))` | 1 | 12 |
| {a(2), b(3)} → c(10) | `(10, :both((2, 3)))` | 1 | 15 |
| {a(2), b(3)} → b(4) → c(10) | `(10, :b(4))` | 1 | 40 |
| c(10) → {b(3), a(2)} | `(10, :both((2, 3)))` | 1 | 15 |
| c(8) → c(10) → a(2) | `(10, :a(2))` | 1 | 12 |
| {b(3), c(10), a(2)} | `(10, :both((2, 3)))` | 1 | 15 |
| a(2) → b(3) | none | 0 | 0 |

An admitted conjunction can contribute both current readings. A disjunction
contributes only the selected data. The `:both` alternative can carry both
observations. A comma can complete on either side, so neither component
alone has unconditional currency. Never promote a pending value to current
by unpacking it. A constant, an ignored argument and a guard contribute no
sample. Keep `~> both` as an independently declared packet contract in T08
and T21.

The selected arm runs its own checked block. Different arms can write
different destinations. A later statement sees earlier candidate writes.
Guards run before the block and a failed guard evaluation aborts the turn.
A false guard advances to the next arm. Repeated binders compare their
semantic projections, including units and residual array shapes, before
the authored guard. For example, `:both((x, x))` accepts 1 m paired with
100 cm and fails to match 1 m paired with 1 cm. A length and acceleration
cannot be compared. Transparent immutable aliases of the same observation
share its current evidence. Separate provider reads need their own evidence.

Graph revision 24 carries a bounded postorder reduction for triggers.
The activation receives one subject. Revision 25 uses backward schema references
when a reduction contains more than one disjunction. Validate the reference
order, root identities, depth, expanded cost, arities and nested payloads
before execution. Both revisions have the same occurrence and ownership rules.

A packet can activate an ordinary producer called `tick`. Only a requested
step supplies the unbound `tick` occurrence. After admission a selected
capture must have a supplied or previously committed value. Abort discards
the staged capture along with pending replacements, releases, writes and
sends. A compatible replacement preserves pending tags, values and versions
by mapped state owner, ordered producer tree, grouping, observable tags,
resolved observation endpoint and schema, shape and unit scale. Source
offsets locate diagnostics only. A formatting edit may move a handler
without invalidating a pending value. Reset discards an incompatible
pairing and waits for new arrivals. Under strict preservation
a pending arrival without a destination prevents publication of the replacement.
Check current-attempt evidence again at the protected use.

## Exit criteria

Record exact compiler revisions, diagnostics and spans, traces, removed
code and test commands. Report the original 283 groups separately from
the 22 temporal cases. Parser success or a passing subset cannot close a
case. Recheck production evidence after the downstream array layer lands
before closing the gate for `integration/v0.4`.
