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
clock. Direct obligations retain graph revision 20. Revision 21 carries
a required activation in addition to each producer. This numbering is
independent of module interface revisions. An older reader must reject
a graph if it cannot enforce its obligations.

## Exit criteria

Record exact compiler revisions, diagnostics and spans, traces, removed
code and test commands. Report the original 283 groups separately from
the 22 temporal cases. Parser success or a passing subset cannot close a
case. Recheck production evidence after the downstream array layer lands
before closing the gate for `integration/v0.4`.
