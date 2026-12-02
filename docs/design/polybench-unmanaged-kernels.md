# PolyBench unmanaged whole-kernel execution

**Current implementation handoff:** [polybench-compact-next-implementation.md](polybench-compact-next-implementation.md), reviewed through `e6828f716e47eed9869983d4c2df3c37f65764db` (r242). Follow that brief for the next work. The r233 evidence and milestones below record the original boundary correction; capacity planning, direct rectangles, elementary ordered folds, identity masks, transpose views, vector reshapes, uniform fills, and restricted tagged-phase execution have since landed.

## Decision and current status

The primary objective is C parity for complete unmanaged numerical kernels with caller-owned storage. The user's December 2, 2026 correction supersedes the managed-only primary timing boundary. Keep the fixed thirty programs, fifteen optimization cases, fifteen holdouts, inputs, strict floating-point settings, and correctness oracles.

All thirty original and bytecode-decoded artifacts now execute correctly through the standalone compact host, with a complete compact-owned performance baseline. The caller-owned fixed-workspace ABI remains unimplemented. Next: eliminate per-call heap work and unnecessary intermediate materialization. Measurements below come from committed upstream receipts; no numerical benchmarks ran in the review environment.

Preserve separate managed checked, compact-owned, and caller-workspace histories. Do not count a change in measurement boundary as a compiler speedup or append compact measurements to managed acceptance history.

## Current complete compact baseline

Compiler commit `5dbbe82d347d3fd64c3b08de9a89a227fdbda28a` qualifies all thirty original and decoded artifacts: each emits a linked compact instance, original/decoded outputs agree exactly, and every required live-out has finite agreement with strict C. Qualification itself collected zero timing observations. Commit `849449e2dd5c71816fb01bf33db2c6ab7d55937b` then records the complete performance baseline, with 720 observations per partition and 1,440 total.

| Partition | Recorded compact-owned time / strict C kernel time, geometric mean |
|---|---:|
| Optimization fifteen | 5.4643175× |
| Holdout fifteen, aggregate only | 16.5765644× |

The measured Mech call is standalone `mech_compact_closed_v2` over prepared typed input and output slots. Private `Heap` initialization, allocation, entry, and reclamation remain timed, using the system allocator. Parsing, linking, input binding, validation, and publication are outside. C runs its original kernel over previously allocated, reset buffers. Both actors use an untimed validation/warm-up call, matching cache preparation, and a fresh process per observation. These are complete compact-owned results, not caller-workspace results.

The r233 worker validates the untimed call's outputs; its second, timed call checks status before freeing outputs. The new caller-workspace worker must inspect the timed call's outputs after stopping the timer and before releasing or resetting their storage.

The new compact protocol selects changes using optimization fifteen and targets a holdout aggregate below 1.0 after freezing the candidate. Do not inspect individual holdout performance to choose work. On optimization cases, GEMM is 1.105×, Doitgen 1.337×, 3mm 3.630×, Durbin 16.315×, and Gram–Schmidt 177.760×. Removing the managed evaluator has not removed all compiler or storage costs.

The earlier r232 pilot linked five cases, timed four optimization cases, and collected zero holdout timings. Its missing `SumColumns`, cell-access, and matrix-binary lowerings are now implemented; they are no longer the next milestone.

Sources: [r233 qualification](https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/tests/fixtures/polybench/training-experiments/r233-compact-polybench-qualification.json), [complete baseline](https://github.com/mech-lang/mech/blob/849449e2dd5c71816fb01bf33db2c6ab7d55937b/hosts/gpu/tests/fixtures/polybench/training-experiments/r233-compact-polybench-baseline.json), [compact optimization protocol](https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/tests/fixtures/polybench/compact-optimization-protocol.json), [historical r232 pilot](https://github.com/mech-lang/mech/blob/ac6341fd699d5aa65648f783f0935273ab95b1dc/hosts/gpu/tests/fixtures/polybench/training-experiments/r232-direct-compact-products-pilot.json).

## Why the historical boundary needed correction

The driver's managed mode constructs canonical inputs, a `ManagedMemoryBudget`, execution limits, and managed output slots, then times `JitProgramArtifact::evaluate_into`. Parsing, compilation, and initial JSON-to-`Value` construction are outside. Per-call native arena import, resource checks, numerical execution, output construction, and publication remain inside. Those historical ratios included runtime obligations beyond standalone numerical execution.

The C adapter allocates and initializes arrays before the kernel measurement, saves their initial contents, and performs an untimed warm-up. Before every measured call it restores the arrays, flushes the cache, and then times the original `kernel_*` invocation. Its separate fresh-allocation comparison has a different boundary.

The r233 baseline corrects the managed-host mismatch, while retaining private allocation costs absent from the C kernel interval.

Evidence pinned to the reviewed source:

- [Checked driver](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/examples/polybench_qualification.rs)
- [Fixture and original measurement contract](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/tests/fixtures/polybench/README.txt)
- [Original C adapter generator](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/scripts/prepare-polybench-c.py)

## Execution contract

The timed export computes the complete unchanged source from current inputs. Its contract admits typed scalars, borrowed read-only views, exclusively mutable views, output views, and caller workspace. Describe element types, dimensions, strides, alignment, capacities, aliasing, and workspace requirements using canonical types and proof metadata.

An exclusive input may also be an output when the compiler proves that the source's immutable updates can use that storage without changing observable results. The caller must not retain an overlapping live alias that violates this contract. Managed callers retain their original alias guarantees through their adapter; the raw export has its own explicit ownership preconditions.

Allocate storage and bind immutable geometry before timing. Revalidate facts that can change between calls. Binding must not compute products, partial reductions, recurrence states, or other input-content-dependent work in advance.

| Work | Placement in the kernel comparison |
|---|---|
| Parsing, lowering, code generation, linking, loading | Outside both timers |
| Backing-buffer and workspace allocation | Outside both timers |
| Restoring initial input arrays | Outside both timers |
| Cache preparation and untimed warm-up | Symmetric for both implementations |
| Required products, reductions, recurrence transitions, and updates | Inside the timed export |
| Algorithm-required zeroing, temporary initialization, and copies | Inside, unless legitimately eliminated by compiler proof |
| Managed budgets, canonical snapshots, and managed publication | Absent from the unmanaged entry |
| Output extraction and correctness comparison | After timing |

Preserve source-required arithmetic order, bounds behavior, and numerical semantics unless a compiler proof or the documented raw-entry preconditions discharge a check. Do not remove finite-result checks merely because fixture outputs happen to be finite. Invalid raw pointers are the caller's responsibility, as with a C library ABI; this does not authorize assuming arbitrary numerical properties of valid buffers.

A workspace-sufficient call must not grow the heap; derive a checked size/alignment query before execution. A bounded caller-owned arena is valid once exclusive provenance, capacity, output lifetime through consumption, and complete same-work execution are qualified. Its allocation and owner helpers remain timed and reported. Compiler-assigned offsets can remove them subsequently. Algorithm-required initialization stays inside; test changed inputs and poisoned scratch.

## Reuse the existing compiler and compact full-program path

Keep one semantic lowering and one Cranelift backend. Extend the compact full-program execution contract and its storage adapter. Do not create hand-written PolyBench implementations, emit C as the numerical implementation, dispatch by benchmark name, or build a separate optimization pipeline.

The existing whole-program starting point is `emit_compact_closed_object_for_diagnostic` in `hosts/gpu/src/native_artifact/program/compiler.rs`, backed by `program/compact`. The r233 qualification establishes complete PolyBench execution through this route. Its diagnostic API name does not certify a general caller-workspace storage contract.

The following existing seams should be reused:

| Source | Existing capability | Required next use |
|---|---|---|
| `program/compiler.rs` | Compact layout inventory and whole-program object emission | Preserve original/decoded qualification; expose the caller-workspace contract |
| `program/compact/layout.rs` | Typed scalars, products, tagged values, and array views | Describe raw input/output storage without managed `Value` identities |
| `program/compact/recipes.rs` | Source-derived recipes now covering all thirty fixtures | Preserve coverage and explicit unsupported diagnostics; never add managed fallback |
| `program/compact/arrays.rs` | Concrete array storage operations | Add caller-workspace storage where bounded backing is proved |
| `program/compact/numeric_matrices.rs` | Shared product, transpose, sum, unary, and binary kernels | Eliminate unnecessary materializations and bind surviving results to caller storage |
| `program/compact/phases.rs` and phase proofs | Admission and composition of shared numerical phases | Explain missed selection and carry valid source-derived proofs into compact execution |
| `program/codegen/numeric_product_epilogues.rs` | `emit_at` emits arithmetic; `emit_entry` adds managed prepare/finish | Reuse `emit_at` with raw views and workspace for complete product chains and epilogues |
| `program/codegen/numeric_minimal.rs` and `numeric_compact.rs` | Typed numerical boundaries and shared scalar/array emission | Reuse their proof and instruction machinery within complete-source execution |

`numeric_product_epilogues::emit_entry` adds managed `NumericProductPrepare` and `NumericProductFinish` callbacks. Bind its shared `emit_at` body over `NumericProductFrame` without those callbacks.

Compact storage imports include `mech_compact_allocate`, `mech_compact_writable`, and `mech_compact_free`. Audit their transitive calls and implement caller-workspace backing.

`Heap::with_owner_storage` supplies owner descriptors, not caller-owned matrix payload storage. A minimal runtime bridge can add a bounded workspace sidecar behind the existing owner registry, preserving the current whole-program ABI and numerical object. It must use genuine registered owners, bound bookkeeping as well as payloads, reject exhaustion without global allocation fallback, and avoid freeing or transferring caller-backed payloads into owning containers. Keep outputs alive until checking finishes; reset only after their leases end. Serial qualification can precede a separate disjoint-workspace design for parallel workers. This bridge is proposed work, not implemented by the accompanying reporting/inventory patch.

`emit_minimal_numeric_object_for_diagnostic` exports selected closed regions. Use it for investigation, never as a complete PolyBench result.

Pinned sources: [compiler facade](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/src/native_artifact/program/compiler.rs), [compact array storage](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/src/native_artifact/program/compact/arrays.rs), [product emission seam](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/src/native_artifact/program/codegen/numeric_product_epilogues.rs).

## Use the existing baseline and inspect emitted execution

Start from the complete r233 qualification and baseline. Re-running coverage is a regression check after changes, not an unresolved prerequisite to optimization. Use `compact-layout`, `emit-compact=PATH`, and `emit-compact-decoded=PATH` with `SAMPLES=0`; existing `emit-object=PATH` is the managed-program object route.

Compact object emission now validates fixture schema and extents using a `ManagedMemoryBudget` during untimed preparation. That validation is not part of the linked measured entry. The diagnostic commands do not time kernels or certify a caller-workspace ABI; `bare_kernel_qualified: false` remains appropriate.

On the compiler machine, build and retain a coverage inventory for comparison with r233:

```sh
cargo build --release -p mech-gpu --no-default-features --features canonical-native-program --example polybench_qualification
python3 scripts/inventory-polybench-compact.py --driver "${CARGO_TARGET_DIR:-target}/release/examples/polybench_qualification" --output /tmp/mech-polybench-compact-inventory.json
```

Retain all thirty entries and complete diagnostics. This command is compile coverage only and collects no holdout timing. For optimization cases, inspect emitted metadata and the whole-source call graph to identify materialization sites and rejected phase proofs.

To inspect one source directly, provide its existing C-derived input JSON and use the driver modes:

```sh
polybench_qualification hosts/gpu/tests/fixtures/polybench/3mm.mec /path/to/3mm.inputs.json 0 compact-layout > /tmp/3mm.inventory.json
polybench_qualification hosts/gpu/tests/fixtures/polybench/3mm.mec /path/to/3mm.inputs.json 0 emit-compact=/tmp/3mm.compact.o
polybench_qualification hosts/gpu/tests/fixtures/polybench/3mm.mec /path/to/3mm.inputs.json 0 emit-compact-decoded=/tmp/3mm.decoded.o
```

Object emission writes adjacent metadata. Preserve the original/decoded equivalence checks when changing proofs or storage. The local review environment has not rebuilt or rerun the numerical qualification.

## Milestone 1: move the complete 3mm caller to fixed workspace

The complete unchanged 3mm source is already qualified. Use it as a controlled first caller-workspace case: its source specifies `E = A ** B`, `F = C ** D`, and `E ** F` with the reference association. Continue computing all three products from current A, B, C, and D buffers. Intermediate computation stays inside the timer; backing allocation is outside.

Reuse the new compact matrix lowering and shared product emitter. Add the workspace-size/alignment contract and caller-storage binding. A qualified bounded arena can establish this first baseline without hidden heap growth; it does not by itself remove per-operation allocation or ownership helpers. Keep their execution inside the measurement. Direct compiler-assigned offsets and liveness-based storage reuse are the next reduction, not prerequisites for measuring a qualified complete kernel. Reject compilation explicitly when required operations or workspace bounds are unsupported. No managed fallback is permitted in this mode.

Retain minimal object linkage, all live-outs, original/decoded agreement, changed-input and poisoned-scratch checks, and allocation/callback audits. Then record the caller-workspace baseline. Compare storage adapters with matched measurements of the same numerical object; subtracting unrelated historical medians does not identify adapter cost. Extend the admitted workspace contract across the existing complete suite without waiting to measure individually qualified optimization cases.

Source: [unchanged 3mm program](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/tests/fixtures/polybench/3mm.mec).

## Milestone 2: eliminate materialization and reuse phase proofs

Run this work alongside the bounded-arena bridge. The r233 qualification records the following optimization-case storage activity:

| Case | Logical payload requests | Peak live payload bytes |
|---|---:|---:|
| Gram–Schmidt | 16,725 | 28,976 |
| Durbin | 409 | 1,088 |
| Cholesky | 2,991 | 13,568 |

Their archived metadata reports empty `numeric_phases`, `word_collections`, and `private_indexed_chains`. `numeric_matrices::emit` allocates a fresh result for every shared product, transpose, sum, unary, or binary kernel. These are logical requests, not proven system `malloc` calls, copied-byte counts, or time attribution.

The runtime already has small-scratch reuse. A simple non-recycling bump arena must cover cumulative requests, not merely peak live bytes. Qualify the small fixed 3mm case first, then use liveness-based recycling or compiler placement for recurrence-heavy programs.

Concrete integration limits exist. `codegen/numeric_compact.rs` rejects `Operation::Reduce` and `Operation::Map` with “scalar fold requires canonical finite source admission”. In `compact/phases.rs`, normal nested-phase admission requires more than one loop and `!checked_children`, alongside a separate complete-readonly-frame route. The private route is environment-gated and rejects several tagged, growing, and prepaid forms. Shared primitive emitters therefore do not automatically reuse whole-phase proofs. The exact reason each Gram–Schmidt proof is skipped still needs tracing; do not simply disable `checked_children` admission.

Reuse `readonly_numeric.rs` with `numeric_phase_reductions::{emit_recorded, emit}`, `TypedMapFolds`, `OrderedMapDots`, and `AffineMapCells`; maps and projection consumers live in `numeric_phase_maps.rs`. Bridge these proofs into raw views and exclusive phase banks, retaining old views until simultaneous outputs are complete, then publish the result. Cholesky's ordered folds are a controlled first bridge; Gram–Schmidt's projections offer a larger target. A faster allocator alone leaves materialization and traversals intact.

Use general view composition and fusion to avoid materializing transpose/slice results consumed only by a product or reduction. ATAX and BiCG offer complete-source transpose/product cases. Preserve geometry, aliasing, and arithmetic order. For Gram–Schmidt, investigate column extraction, ordered projection/reduction, normalization, and update composition; measure allocation sites, copied bytes, and materialized cells before attributing its 177.760× ratio to any one cause.

Durbin must execute the entire recurrence from the original r and initial y, including coefficient initialization, ordered reductions, divisions, reflected-prefix updates, and the final state. Gram–Schmidt must execute every pivot, normalization, projection, and matrix update and expose all required live-outs. Do not pass precomputed coefficients, normalized columns, or partial projections into the timed export.

Prove which banks can update in place and where simultaneous source updates require distinct storage. Retain source-required copies until a proof removes them. Measure complete kernels, including initialization and final control transitions, rather than summing regional timings.

Sources: [r233 counters and archive](https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/tests/fixtures/polybench/training-experiments/r233-compact-polybench-qualification.json), [matrix emission](https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/src/native_artifact/program/compact/numeric_matrices.rs), [fold/map rejection](https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/src/native_artifact/program/codegen/numeric_compact.rs), [phase admission](https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/src/native_artifact/program/compact/phases.rs), [shared phase lowering](https://github.com/mech-lang/mech/blob/5dbbe82d347d3fd64c3b08de9a89a227fdbda28a/hosts/gpu/src/native_artifact/program/codegen/readonly_numeric.rs).

## Milestone 3: qualify storage changes and measure the objective

Preserve the established original/decoded correctness of all thirty sources while qualifying caller-workspace support. Any unsupported storage contract must remain explicit. Complete-partition coverage gates aggregate claims, not individual complete-kernel measurements. Measure qualified optimization cases while workspace support grows; there is no all-fifteen gate. Never omit slow cases from a complete aggregate or substitute regional diagnostics.

Use only the optimization fifteen for performance diagnosis and tuning. Freeze a complete candidate before holdout measurement, and use holdout aggregate reporting without case-driven selection. Retain the original C sources, MINI/F64 configuration, strict flags, input fixtures, and tolerances. Reuse the C kernel adapter boundary; keep its fresh-allocation comparison separate.

Publish unmanaged whole-kernel performance and managed checked-call performance separately. Attribute adapter cost only through a matched experiment with a common numerical body; subtracting unrelated medians does not isolate it. The primary C-parity claim belongs to the unmanaged whole-kernel comparison. Numerical scheduling, SIMD, tiling, and parallel work should subsequently be prioritized using this new baseline.

## Acceptance checks

A complete export qualifies for caller-workspace performance claims when these checks hold. Aggregate claims also require complete coverage of their stated members:

1. Complete original/decoded exports produce every required C live-out, including changed-input, repeated-call, and poisoned-scratch checks.
2. Validate timed outputs after timing, before storage release; match C's restoration, warm-up, cache policy, and result consumption.
3. Audit the transitive call graph: no managed snapshots, generic operation dispatch, budgets, or publication. Explicitly account for legitimate math/memory helpers such as `sqrt` and `memmove`.
4. Sufficient caller workspace permits no hidden heap growth. Required initialization and copies remain timed; outputs survive until consumption.
5. Link through the minimal caller, reuse shared semantic plans and emitters, and diagnose unsupported contracts without managed fallback.
6. Identify the execution contract and preserve the meaning of historical measurements.

Implement caller workspace and shared phase/view/fusion optimizations against the established complete-source baseline. Measure their effects before claiming parity.
