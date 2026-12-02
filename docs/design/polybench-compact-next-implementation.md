# PolyBench compact implementation: next commits

## Handoff and decisions

Implement against `e6828f716e47eed9869983d4c2df3c37f65764db` and preserve the fixed thirty sources, fifteen optimization programs, fifteen holdouts, MINI/F64 inputs, strict C reference, and existing tolerances. The nine r234–r242 changes are retained compiler improvements. The latest independent optimization confirmation is **3.258911716717× C**; the holdout aggregate is **7.729992482205× C**. All thirty original and decoded artifacts remain qualified. These are complete compact-owned calls, not regional substitutes. [r242 receipt][r242]

The historical r233 levels were 5.4643175× and 16.5765644×. That trajectory is encouraging, but the campaigns are unmatched: do not present their quotient as a measured cumulative compiler speedup. Preserve matched previous/candidate comparisons and their confidence intervals. [r233 baseline][r233]

The agent is now optimizing the correct standalone compact path. The remaining architectural deliverable is **caller-owned bounded workspace**: the current protocol still times private heap initialization, allocation, and cleanup. Its gains are valid for that stated boundary; they do not establish the requested allocation-free backing contract. Maintain separately named managed, compact-owned whole-call, and caller-workspace histories. [Current compact protocol][protocol]

The following work is complete and must not be proposed again as missing functionality:

| Round | Completed change |
|---|---|
| [r234][r234] | Exact comprehension capacity |
| [r235][r235] | Direct dense F64 collection writes |
| [r236][r236] | Whole-rectangle map lowering |
| [r237][r237] | Elementary map/ordered-sum fusion |
| [r238][r238] | Rectangular identity masks |
| [r239][r239] | Nonescaping transpose/product views |
| [r240][r240] | Vector transpose as reshape |
| [r241][r241] | Uniform F64 bulk fills |
| [r242][r242] | Restricted complete tagged phases with captures and fixed views |

“Elementary folds work” does not mean arbitrary outer `Reduce` phases are admitted. “Tagged phases work” does not mean map banks, transactional updates, and projection consumers are integrated. Preserve those distinctions when choosing the next patch. The compact emitter still rejects general `Operation::Reduce`/`Operation::Map`; tagged admission retains explicit restrictions. [Compact numeric emitter][numeric-compact], [phase admission][phases]

Proceed in two concurrent workstreams. **A finishes the execution boundary. B removes remaining source work and integrates existing proofs.** A does not wait for all thirty workspace cases; B does not wait for A’s complete rollout.

## Workstream A: finish the caller-workspace boundary

### A1 — Validate the timed invocation’s outputs

Fix the standalone worker before collecting another primary workspace result. The current r242 worker still validates its untimed call, then checks only status on the timed call before freeing outputs. Preserve warm-up validation, but also inspect every required live-out from the actual measured invocation after stopping the timer. Output storage and its owners must remain valid until inspection finishes. Compare original and decoded artifacts, and record output shape, finite agreement, error, and status. [Current archived worker and campaign][worker]

Use this explicit order:

1. Prepare typed inputs, output slots, contexts, capacities, and workspace outside timing.
2. Restore mutable inputs to the same initial state as C; apply the matched warm-up/cache policy.
3. Start the timer, invoke the complete `mech_compact_closed_v2` entry once, and stop the timer.
4. Validate that invocation’s status and complete outputs.
5. Release outputs and reset/reclaim storage only after inspection.

Keep the old compact-owned whole-call measurement as a separate lane. For the new matched adapter experiment, construct both system-heap and workspace contexts outside the primary timer and clean them up afterward. Time the **same numerical object and entry** with each adapter. Per-operation storage-service costs incurred by that entry remain inside its timer; moving cleanup outside is not permission to conceal those costs. Record the new boundary instead of splicing results into historical receipts.

### A2 — Add bounded caller backing behind the existing v2 entry

Keep `mech_compact_closed_v2` and the existing array-view/owner layout for this first bridge. Implement bounded backing in `compact_runtime/mod.rs`, `owner_registry.rs`, and a private workspace module. Prepare the registry/context before timing; its metadata may live in that prepared context, but must not grow during entry. Derive required space from geometry and source allocation/lifetime facts. A non-recycling arena needs a bound on cumulative requests, not merely peak live bytes. Use the fixed acyclic product graph first, then add proved recycling or explicit destinations for recurrence-heavy programs.

Extend the existing compact storage adapter; do not create another compiler or numerical implementation. `Heap::with_owner_storage` currently supplies owner records, not matrix payload backing. Its registry can still allocate. Supply bounded caller storage for payloads, owner records, registry bookkeeping, and any required scratch metadata. A sufficient-capacity call must make **zero hidden system allocations**, including lazy registry creation. [Compact runtime][runtime]

Use genuine registered owners with correct provenance and lifetime. A borrowed owner-zero view does not grant mutation authority. Admit exclusive input/output reuse through an explicit contract and existing ownership proofs; otherwise preserve the necessary source copy. Bound capacities with checked size/alignment arithmetic and report exact requirements or a conservative proved bound before entry. Exhaustion must return an explicit failure without falling through to the global allocator or managed evaluator.

Caller-backed payloads must never be passed to global deallocation or transferred to an owning container that assumes a system allocation. In particular, prohibit `take_u8`/`Vec::from_raw_parts` transfer for arena-backed owners. Outputs remain borrowed from the caller’s backing until consumed; reset follows the end of those leases. Cover both successful and error cleanup. [Compact runtime ownership and publication][runtime]

A bounded arena is the first implementation. Keep its per-operation allocation, reference, and release helpers timed. Direct compiler-assigned offsets and liveness-based reuse can remove those helpers subsequently; they are not prerequisites to measuring this qualified boundary. Use serial execution initially. Parallel workers require disjoint admitted workspace and an explicit ownership design before activation.

The timer contract is fixed:

| Outside both kernel timers | Inside the complete Mech entry |
|---|---|
| Compilation, linkage, schema/geometry admission | All products, reductions, recurrences, and transitions |
| Backing allocation and reusable context setup | Algorithm-required initialization and zeroing |
| Restoration of original mutable input arrays | Source-required copying unless a valid proof removes it |
| Matched cache preparation | Storage-service calls retained by the chosen adapter |
| Output inspection and final cleanup | Source checks not discharged by proof or explicit raw-entry preconditions |

Never precompute coefficients, reductions, projections, or input-dependent intermediate arrays during binding. Preserve arithmetic order and strict floating-point rules. Test changed inputs and poisoned scratch; fixture initialization is not a license to reuse previous computed results.

### A3 — Qualify 3mm, then GEMM and Doitgen

Start with unchanged 3mm. Its complete entry must execute all three products, `E = A ** B`, `F = C ** D`, then `E ** F`, from the current inputs. Compare the exact same object under system-heap and bounded-workspace adapters. Validate output lifetimes, denial behavior, repeated calls, scratch poisoning, and hidden allocation counts before timing. [3mm source][3mm]

Then qualify GEMM and Doitgen through the same generic adapter. Their current ratios, approximately 1.237× and 1.289×, make them useful checks near parity; neither currently proves that the workspace adapter will close the gap. Avoid benchmark-name dispatch or specially written arithmetic. Timing an individually qualified complete optimization kernel does not require all thirty, or all fifteen optimization kernels, to support workspace first. A partition aggregate does require every stated member.

## Workstream B: integrate proofs and eliminate remaining materialization

### B0 — Explain rejection, measure work, and make transformations compose

Keep instrumentation limited to the regions and storage operations needed by the current witnesses and optimization targets. Extend existing metadata and counters; do not build a separate tracing system or delay the first phase bridge until every compiler path has detailed attribution.

Add source-indexed diagnostic metadata before extending admission. For each candidate phase, record its source header/region, existing proof kind, attempted bindings, selection result, and exact rejection condition. Cover tagged fields, captures, old/new banks, `Map`/`Reduce`, checked children, error exits, aliasing, and output ownership. Report selected phase calls and source sites they cover. Do not label every unselected phase merely “unsupported.”

Add diagnostic counts for logical payload requests, requested bytes, copied initialized bytes, zeroed bytes, materialized cells, and live/peak backing. Attribute them to source operations or phases. Logical requests are not system `malloc` counts. Collect new work counters only in diagnostic builds; score workers without diagnostic instrumentation and identify both object fingerprints. This distinguishes allocation removal, copy removal, fewer scalar operations, and ordinary measurement variation.

Before expanding phases, replace the **global `phases.is_empty()` exclusion of product views** in `compact/emit.rs`. Today, any selected phase disables that compilation unit’s transpose/product views. The comment describes a real constraint: an independently emitted phase cannot consume an unadmitted private view layout. Do not remove the guard blindly. [Compact composition][compact-emit]

Derive compatibility per view/consumer using source footprints, dominance, lifetime, ownership, escape, and the receiving phase’s admitted layout. Preserve ordinary-source fallback for incompatible consumers while keeping unrelated compatible views. Add a generic composability witness containing both a transpose-consuming product and a disjoint eligible phase; verify that both optimizations survive together. Include overlap/escape/shared-owner cases that must remain on the ordinary compact route. Complete this gate before broadening phase selection, so one optimization does not silently undo another.

### B1 — Bridge Cholesky’s outer reductions through admitted views

Elementary ordered folds already reduced Cholesky from 2,991 logical requests to one; its latest ratio is still about 4.135×. The next task is the enclosing source phase and its `Reduce` operations, not another elementary-fold implementation. [r237 receipt][r237], [r242 receipt][r242]

Reuse `codegen/readonly_numeric.rs`, `numeric_phase_reductions::{emit_recorded, emit}`, and the existing typed-map/ordered-dot proofs. Supply raw admitted views and phase storage compatible with the shared layout. Preserve ordered accumulation, source checks, and required old values. A source proof requiring checked-child or recovery obligations must either discharge them legitimately or retain the ordinary compact source route; do not suppress its gate. [Shared numerical lowering][readonly], [reduction emission][reductions]

Qualify a generic ordered-fold phase witness and the complete original/decoded Cholesky program. Require metadata showing which enclosing phase now runs and which source operations it covers. Because allocation is already nearly eliminated, measure addressing, guards, copies, and emitted instruction work rather than assuming the remaining gap is allocator cost.

### B2 — Integrate Gram–Schmidt banks, transactional masks, and projections

This is the largest remaining optimization-case target: approximately **11.192×**, with requests reduced from **16,725 to 150**. Existing rectangle, fold, mask, and vector-view optimizations are retained. Now connect source `map_banks`, transaction/mask proofs, and projection consumers to compact phase storage. Reuse `prepare/numeric_phase/map_banks.rs`, `prepare/numeric_phase/projection_consumers.rs`, `numeric_transaction`, and `codegen/numeric_phase_maps::emit_projection_consumers`. [Bank proofs][banks], [projection proofs][projection-proofs], [map emission][maps]

The source normalizes one column, forms later-column projections, then constructs simultaneous next A/R/Q banks. Keep required old views readable until every dependent output is complete. Prove which destinations can be exclusively updated, which identity regions need no work, and where temporary or double-buffered storage remains necessary. Publish raw outputs only after the complete transition. Preserve the ordered projection sums and all three final matrices. [Gram–Schmidt source][gs]

Record before/after bank copies, materialized cells, allocation requests, and phase coverage. Removing only allocation while retaining complete identity-bank traversal is not the finished transformation. A successful change must reduce demonstrated source work and/or matched complete-kernel time without rewriting the program.

### B3 — Reuse Durbin banks with reflected-prefix semantics

Durbin remains approximately **7.060×**, with **40** logical requests after elementary reduction fusion and vector reshaping. Bridge its enclosing recurrence and reuse fixed banks. The reflected update reads `y[i]` and `y[k-i]` from the same old prefix; a naïve in-place loop can overwrite a value before its partner reads it. Use the existing simultaneous-update/dependency proof to select a valid bank schedule, preserving old values or double buffering where required. [Durbin source][durbin]

Keep coefficient initialization, ordered reduction, division, reflected updates, and final transitions inside entry. Qualify odd/even prefixes, boundary iterations, changed inputs, and decoded equivalence using generic witnesses. Report the remaining copied bytes and live banks, not just the disappearance of allocation requests.

### B4 — Compose Deriche’s outer rows and output destinations

r242 already executes four compact numerical bodies, with 256 observed calls in its Deriche witness. Its **666** requests remain unchanged, and the focused timing interval crosses compiler-control parity. Do not repeat “compile the inner recurrence” as the next task. [r242 witness][r242]

Target row extraction, shared causal/anticausal inputs, result collection, output destinations, and intermediate image views. Carry admitted strided or row views into the existing numerical bodies; bind outputs to reusable destinations when source ownership permits. Preserve both filter directions, horizontal/vertical composition, coefficient arithmetic, and all source-required initialization. Measure removed traversals and bytes. Consider SIMD across independent lines only after the view and destination contract is correct; preserve each line’s dependency and arithmetic order. [Deriche source][deriche]

## Measurement decisions

### Diagnose unchanged-worker variation once

r242 reports unchanged 2mm object **and worker** binaries, yet its confirmation ratio moves from **4.21265× to 6.02888×**. This is not a compiler regression caused by that patch. Do not use that difference to reject changes elsewhere or invent a 2mm regression fix. [r242 receipt][r242]

Predeclare **one 24-block A/A plus strict-C campaign** for 2mm, with byte-identical workers in both Mech actor positions. Record hashes, actor order, block index, raw times, C times, cache policy, and available machine load/thermal information. Balance positions and use the existing fresh-process protocol. Collect no holdout timing. Inspect position and time-order effects before pursuing tiny gains. If identical actors separate materially, correct scheduling or environment contamination and label affected evidence accordingly; do not silently keep sampling until the desired answer appears.

Run this diagnosis alongside implementation. It must not block a clear, large changed-case gain backed by independent matched evidence.

### Select on changed optimization objects; integrate at milestones

For each compiler candidate, declare the expected changed optimization objects and physical-work hypothesis before timing. Retain the existing **24-block matched screen and independent confirmation** on that changed group, using the same strict-C reference and estimator. Record object/worker hashes. If a supposedly unaffected object changes, explain the interaction before treating the declared scope as valid.

Use full thirty-program original/decoded correctness at integration. Run the full optimization fifteen performance comparison **once per assembled milestone**, rather than repeatedly timing every unchanged executable after every microchange. Retain independently confirmed changed-path gains when unchanged-binary variation makes the aggregate inconclusive. If a small changed-path gain remains inconclusive, label it so and move to the next larger mechanism; do not claim a speedup.

Freeze a **hashed integration receipt before launching any holdout timing**. It must identify the candidate commit, compiler and worker fingerprints, included patches, correctness results, optimization evidence, selection decision, execution boundary, and measurement plan. Holdout results are aggregate reporting after that decision, never case-driven diagnosis or selection. Keep current compact-owned and new workspace histories separate.

## Commit sequence and reviewable outputs

Run A1 → A2 → A3 and B0 → B1 → B2 → B3 → B4 concurrently, preserving this dependency order within each workstream:

| Commit | Required reviewable result |
|---|---|
| A1: validate measured outputs | Worker validates timed live-outs after timer and before cleanup; explicit lane/timer metadata |
| A2: bounded caller backing | Checked workspace/registry contract, genuine owners, no hidden growth, safe failure and output lifetimes |
| A3: qualify first workspace kernels | Complete 3mm, then GEMM/Doitgen objects, original/decoded checks, same-object adapter controls and timings |
| B0: diagnostic and composition contract | Per-source rejection/work counters; compatible phase-plus-product-view witness and guarded fallbacks |
| B1: outer ordered phases | Cholesky admitted-view bridge, shared emitter use, complete-source coverage report |
| B2: bank/projection phases | GS bank/transaction/projection integration with measured copy/materialization reduction |
| B3: reflected recurrence banks | Durbin old-prefix correctness and reusable storage evidence |
| B4: row/destination composition | Deriche outer-view/output binding with complete filter correctness and work attribution |

At each integration, retain exact source/object/worker hashes, metadata, original/decoded output checks, allocation/copy observations, raw timing data, estimator results, and the explicit acceptance decision. Record unsupported contracts and fallback reasons. No benchmark-name or input-value dispatch, handwritten replacement kernel, new optimizer, regional benchmark substitution, or hidden managed fallback is permitted.

Build and run native validation on the implementing machine. The current review environment has no Rust toolchain and has not executed these changes. Start with the existing driver build:

```sh
cargo build --release -p mech-gpu --no-default-features --features canonical-native-program --example polybench_qualification
```

Run the repository’s focused native tests for changed mechanisms, runtime-only feature checks, and full original/decoded fixture qualification at integration. Record exact commands and results; do not substitute documentation checks for native validation. Publish individual qualified workspace results immediately, and complete-partition results only when every stated member is qualified.

[r233]: https://github.com/mech-lang/mech/blob/849449e2dd5c71816fb01bf33db2c6ab7d55937b/hosts/gpu/tests/fixtures/polybench/training-experiments/r233-compact-polybench-baseline.json
[qualification]: https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/tests/fixtures/polybench/training-experiments/r233-compact-polybench-qualification.json
[worker]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/qualification/round-242-compact-tagged-phase/matched-evaluation.tar.gz
[r234]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r234-compact-capacity-optimization.json
[r235]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r235-compact-dense-collection.json
[r236]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r236-compact-rectangular-maps.json
[r237]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r237-compact-ordered-folds.json
[r238]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r238-compact-rectangular-masks.json
[r239]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r239-compact-transposed-products.json
[r240]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r240-compact-vector-transpose.json
[r241]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r241-compact-uniform-f64.json
[r242]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/training-experiments/r242-compact-tagged-phase.json
[protocol]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/compact-optimization-protocol.json
[runtime]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/compact_runtime/mod.rs
[numeric-compact]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/codegen/numeric_compact.rs
[phases]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/compact/phases.rs
[compact-emit]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/compact/emit.rs
[readonly]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/codegen/readonly_numeric.rs
[reductions]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/codegen/numeric_phase_reductions.rs
[banks]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/prepare/numeric_phase/map_banks.rs
[projection-proofs]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/prepare/numeric_phase/projection_consumers.rs
[maps]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/src/native_artifact/program/codegen/numeric_phase_maps.rs
[3mm]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/3mm.mec
[gs]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/gramschmidt.mec
[durbin]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/durbin.mec
[deriche]: https://github.com/mech-lang/mech/blob/e6828f716e47eed9869983d4c2df3c37f65764db/hosts/gpu/tests/fixtures/polybench/deriche.mec
