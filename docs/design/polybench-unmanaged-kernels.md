# PolyBench unmanaged whole-kernel execution

## Decision and current status

The primary objective is now C parity for a complete unmanaged numerical kernel with caller-owned storage. The user explicitly authorized this correction on December 2, 2026. It supersedes the earlier requirement that the primary PolyBench score retain the managed checked-call timing boundary. Keep the fixed thirty programs, fifteen optimization cases, fifteen holdouts, input data, strict floating-point settings, and correctness oracles.

This is an implementation brief for an incomplete execution contract. The compact export remains diagnostic. The upstream pilot described below demonstrates a linked whole-program route for a subset, but does not qualify a fixed-workspace bare-kernel ABI or complete-suite parity. No numerical benchmarks were executed in the review environment; the pilot measurements are attributed to their committed repository receipt.

Establish a new, explicitly named unmanaged benchmark baseline. Preserve previous results as managed checked-path measurements. Do not count a change in measurement boundary as a compiler speedup, and do not append unmanaged measurements to the existing managed acceptance history.

## Current upstream pilot

Commit `ac6341fd699d5aa65648f783f0935273ab95b1dc` adds compact F64 matrix products and transpose. Its recorded pilot attempted AOT emission of all thirty original sources. Five linked whole-program callers matched the finite C live-outs: four optimization cases and one holdout used for correctness only. There were **zero holdout timing observations**.

| Optimization case | Recorded compact-owned time / strict C kernel time |
|---|---:|
| 3mm | 3.757× |
| ATAX | 5.082× |
| BiCG | 4.457× |
| Doitgen | 2.270× |

These are diagnostic whole calls with 24 samples per actor. Typed input storage and the raw output word bank were prepared before timing, but compact `Heap` setup and reclamation remained inside. The calls excluded parsing, JIT compilation, snapshot binding, managed invocation, result conversion, and publication. This is progress toward the intended boundary, not a fixed-workspace bare-kernel result. The four-case timings establish neither fifteen-case nor thirty-case performance.

The receipt also identifies unimplemented general source operations. Durbin still needs `SumColumns`; Gram–Schmidt needs `SumColumns` and `MatrixCellAccess`. Preserve these explicit failures and extend the shared lowering rather than substituting a managed call.

Source: [recorded direct compact pilot](https://github.com/mech-lang/mech/blob/ac6341fd699d5aa65648f783f0935273ab95b1dc/hosts/gpu/tests/fixtures/polybench/training-experiments/r232-direct-compact-products-pilot.json).

## Why the target must change

The current driver constructs canonical inputs, a `ManagedMemoryBudget`, execution limits, and managed output slots. It times `JitProgramArtifact::evaluate_into`. Parsing, compilation, and the initial JSON-to-`Value` construction are outside that interval. Per-call native arena import, resource checks, numerical execution, output construction, and publication remain inside it. The fixture README explicitly describes this as the checked CPU path; excluding initial input construction does not mean that raw pointers reach the numerical body directly.

The C adapter allocates and initializes arrays before the kernel measurement, saves their initial contents, and performs an untimed warm-up. Before every measured call it restores the arrays, flushes the cache, and then times the original `kernel_*` invocation. Its separate fresh-allocation comparison has a different boundary.

Consequently, the current Mech/C kernel ratio measures additional Mech runtime obligations as well as generated numerical work. It does not isolate the performance of a standalone Mech numerical library.

Evidence pinned to the reviewed source:

- [Checked driver](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/examples/polybench_qualification.rs)
- [Fixture and original measurement contract](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/tests/fixtures/polybench/README.txt)
- [Original C adapter generator](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/scripts/prepare-polybench-c.py)

## Execution contract

The timed export must compute the complete result of the unchanged source program from the current call's inputs. Its storage contract consists of typed scalar arguments, borrowed read-only views, exclusively owned mutable views, output views, and a caller-provided workspace. The public descriptor must identify element types, dimensions, strides, alignment, capacities, alias rules, and workspace requirements. Use the shared compiler's canonical types and proof metadata rather than a benchmark-specific ABI.

An exclusive input may also be an output when the compiler proves that the source's immutable updates can use that storage without changing observable results. The caller must not retain an overlapping live alias that violates this contract. Managed callers retain their original alias guarantees through their adapter; the raw export has its own explicit ownership preconditions.

Allocate buffers and workspace before timing, as the C kernel adapter does. Bind reusable immutable geometry outside timing. Rebind or validate any facts that can change between invocations. Binding must not compute matrix products, partial reductions, recurrence states, numerical outputs, or other input-content-dependent work in advance.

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

A workspace-sufficient call must not grow the heap. If workspace requirements depend on shape, derive a checked size/alignment query before execution. A bounded caller-owned arena is a valid first workspace implementation when exclusive storage provenance, sufficient capacity, output lifetime through result consumption, and the complete same-work contract are qualified. Arena allocation and owner helpers may remain inside the timed call; their presence and costs must be reported. Compiler-assigned offsets can remove that work subsequently. Required state initialization remains part of the kernel when it is part of the algorithm. The kernel must work with poisoned scratch and newly changed inputs, not only with storage left by the warm-up.

## Reuse the existing compiler and compact full-program path

Keep one semantic lowering and one Cranelift backend. Extend the compact full-program execution contract and its storage adapter. Do not create hand-written PolyBench implementations, emit C as the numerical implementation, dispatch by benchmark name, or build a separate optimization pipeline.

The existing whole-program starting point is `emit_compact_closed_object_for_diagnostic` in `hosts/gpu/src/native_artifact/program/compiler.rs`, backed by `program/compact`. It lowers the ordinary canonical plan and emits compact native code. Its diagnostic designation is real: complete unmanaged execution and storage guarantees must be qualified before a supported kernel API replaces that designation.

The following existing seams should be reused:

| Source | Existing capability | Required next use |
|---|---|---|
| `program/compiler.rs` | Compact layout inventory and whole-program object emission | Inventory actual blockers; expose a qualified complete-kernel export after coverage and ABI validation |
| `program/compact/layout.rs` | Typed scalars, products, tagged values, and array views | Describe raw input/output storage without managed `Value` identities |
| `program/compact/recipes.rs` | Source-derived operation recipes with explicit unresolved primitives | Add general missing lowerings; never convert unresolved operations into managed fallback |
| `program/compact/arrays.rs` | Concrete array storage operations | Add caller-workspace storage where bounded backing is proved |
| `program/compact/numeric_matrices.rs` | Upstream compact F64 products and transpose | Reuse the newly demonstrated complete matrix path while replacing owned per-call storage with caller workspace |
| `program/codegen/numeric_product_epilogues.rs` | `emit_at` emits arithmetic; `emit_entry` adds managed prepare/finish | Reuse `emit_at` with raw views and workspace for complete product chains and epilogues |
| `program/codegen/numeric_minimal.rs` and `numeric_compact.rs` | Typed numerical boundaries and shared scalar/array emission | Reuse their proof and instruction machinery within complete-source execution |

The distinction between numerical emission and host adaptation already exists. `numeric_product_epilogues::emit_entry` performs `NumericProductPrepare` and `NumericProductFinish` operations; `emit_at` emits the numerical body over `NumericProductFrame`. A new numerical boundary should bind the same source-derived recipe without those managed callbacks.

The compact path still imports storage operations such as `mech_compact_allocate`, `mech_compact_writable`, and `mech_compact_free`. Therefore, selecting compact emission alone does not establish a caller-workspace kernel. Audit the transitive call graph and implement the required storage policy.

`Heap::with_owner_storage` supplies owner descriptors, not caller-owned matrix payload storage. A minimal runtime bridge can add a bounded workspace sidecar behind the existing owner registry, preserving the current whole-program ABI and numerical object. It must use genuine registered owners, bound bookkeeping as well as payloads, reject exhaustion without global allocation fallback, and avoid freeing or transferring caller-backed payloads into owning containers. Keep outputs alive until checking finishes; reset only after their leases end. Serial qualification can precede a separate disjoint-workspace design for parallel workers. This bridge is proposed work, not implemented by the accompanying reporting/inventory patch.

The smaller `emit_minimal_numeric_object_for_diagnostic` is useful for investigation but exports selected closed regions under restrictive eligibility rules. It is not a substitute for compiling the complete source. A favorable dot-product or recurrence-region result cannot stand in for a complete PolyBench result.

Pinned sources: [compiler facade](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/src/native_artifact/program/compiler.rs), [compact array storage](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/src/native_artifact/program/compact/arrays.rs), [product emission seam](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/src/native_artifact/program/codegen/numeric_product_epilogues.rs).

## First action: run the compile inventory

Use the upstream CLI names `compact-layout` and `emit-compact=PATH`; do not add duplicate provisional aliases. `compact-layout` returns inventory JSON on stdout. The accompanying qualification patch requires `SAMPLES=0` for both modes, returns before creating the managed memory budget, and identifies their output as diagnostic with `bare_kernel_qualified: false`. Existing `emit-object=PATH` remains the managed-program object route.

On the compiler/benchmark machine, build the updated diagnostic driver and reproduce or update the coverage inventory before implementing another optimization:

```sh
cargo build --release -p mech-gpu --no-default-features --features canonical-native-program --example polybench_qualification
python3 scripts/inventory-polybench-compact.py --driver "${CARGO_TARGET_DIR:-target}/release/examples/polybench_qualification" --output /tmp/mech-polybench-compact-inventory.json
```

Retain the result for all thirty programs, including failures and exact compiler diagnostics, and compare it with the committed pilot. This is compile coverage only; execution correctness is a separate step, and no holdout timings are collected. The next engineering decision must use the actual missing operation, proof, or storage contract reported by this inventory. The pilot's five linked matches do not establish complete coverage.

To inspect one source directly, provide its existing C-derived input JSON and use the driver modes:

```sh
polybench_qualification hosts/gpu/tests/fixtures/polybench/3mm.mec /path/to/3mm.inputs.json 0 compact-layout > /tmp/3mm.inventory.json
polybench_qualification hosts/gpu/tests/fixtures/polybench/3mm.mec /path/to/3mm.inputs.json 0 emit-compact=/tmp/3mm.compact.o
```

Object emission writes adjacent metadata. Inventory or object success means only that this diagnostic stage completed. Neither command measures a kernel or certifies the raw ABI. This brief does not claim that the thirty-program inventory has been executed in the review environment.

## Milestone 1: move the complete 3mm caller to fixed workspace

The upstream pilot has already linked and checked the complete unchanged 3mm source. Extend that demonstrated path to caller-owned workspace. The source specifies `E = A ** B`, `F = C ** D`, and `E ** F` with the reference association. The exported entry must continue to compute all three products from the current A, B, C, and D buffers. Intermediate matrix computation stays inside the timer; backing-storage allocation is outside.

Reuse the new compact matrix lowering and shared product emitter. Add the workspace-size/alignment contract and caller-storage binding. A qualified bounded arena can establish this first baseline without hidden heap growth; it does not by itself remove per-operation allocation or ownership helpers. Keep their execution inside the measurement. Direct compiler-assigned offsets and liveness-based storage reuse are the next reduction, not prerequisites for measuring a qualified complete kernel. Reject compilation explicitly when required operations or workspace bounds are unsupported. No managed fallback is permitted in this mode.

Retain genuine object linkage through the minimal caller. Validate every required live-out against the existing C oracle. Check repeated calls with changed inputs and scratch poisoning. Audit imports, allocations, and reached callbacks. Only then record the fixed-workspace kernel baseline. Keep the existing compact-owned pilot as a separately named diagnostic comparison; subtracting its unrelated medians does not identify the cost of the new storage adapter.

Source: [unchanged 3mm program](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/tests/fixtures/polybench/3mm.mec).

## Milestone 2: extend general operation coverage and complete recurrences

In parallel with workspace binding, extend the existing compact adapter to ordinary matrix binary operations. The pilot inventory lists `MatrixAdd` for MVT and `MatrixAdd` plus `MatrixMultiply` for 2mm and GEMM. Here `MatrixMultiply` means elementwise/scalar multiplication; matrix products are the distinct `MatrixMatmul` factory already supported by the new adapter. Reuse `f64_matrix_binary_op` and the shared numerical emitter rather than introduce a second vocabulary. Recompile the complete sources after each coverage increment because resolving one pending primitive can expose another proof or storage gap.

For the already linked ATAX and BiCG programs, compose transpose into product addressing using general source-derived view proofs. Their pilot objects materialize the transpose. Preserve logical geometry, alias rules, and reduction order while eliminating that storage and traversal when proved valid.

Extend the same boundary to source state machines and multi-output computations. The pilot now gives concrete blockers: implement general ordered `SumColumns` and `MatrixCellAccess` lowering, then resolve any additional blockers exposed by complete compilation. Reuse existing numeric proofs and emitters; add missing complete-program composition and workspace placement.

Durbin must execute the entire recurrence from the original r and initial y, including coefficient initialization, ordered reductions, divisions, reflected-prefix updates, and the final state. Gram–Schmidt must execute every pivot, normalization, projection, and matrix update and expose all required live-outs. Do not pass precomputed coefficients, normalized columns, or partial projections into the timed export.

Prove which banks may be updated in place and where simultaneous source updates require distinct or double-buffered storage. Preserve required copies until the proof removes them. Qualify complete source coverage, including initialization and final control transitions, rather than summing timings from separately called regions.

Sources: [Durbin](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/tests/fixtures/polybench/durbin.mec), [Gram–Schmidt](https://github.com/mech-lang/mech/blob/3200b6c820c050c91a6a47bebc3ca598685bbe93/hosts/gpu/tests/fixtures/polybench/gramschmidt.mec).

## Milestone 3: complete coverage and measure the new objective

Apply the same general lowering and storage rules to all thirty sources. Each inventory entry must become either a qualified complete export or an explicit unsupported result. A missing or incorrect case makes that partition's aggregate incomplete. Complete-partition coverage is required for an aggregate performance claim, not for timing an individually qualified complete kernel. Measure qualified optimization cases while coverage grows; there is no requirement to wait for all fifteen. Never omit slow cases from a complete aggregate or substitute regional diagnostics.

Use only the optimization fifteen for performance diagnosis and tuning. Freeze a complete candidate before holdout measurement, and use holdout aggregate reporting without case-driven selection. Retain the original C sources, MINI/F64 configuration, strict flags, input fixtures, and tolerances. Reuse the C kernel adapter boundary; keep its fresh-allocation comparison separate.

Publish unmanaged whole-kernel performance and managed checked-call performance separately. Attribute adapter cost only through a matched experiment with a common numerical body; subtracting unrelated medians does not isolate it. The primary C-parity claim belongs to the unmanaged whole-kernel comparison. Numerical scheduling, SIMD, tiling, and parallel work should subsequently be prioritized using this new baseline.

## Acceptance checks

A complete individual export is ready for unmanaged performance claims when the following checks hold. Partition and suite claims additionally require complete coverage of their stated members:

1. The export computes every required output of the unchanged source from current inputs, with complete source-operation coverage recorded.
2. Correctness holds for the pinned C live-outs and meaningful changed-input/repeated-call checks; poisoned scratch cannot supply a previous result.
3. Input restoration, warm-up, cache preparation, timing, and result consumption are symmetric with the C adapter.
4. The timed transitive call graph excludes managed snapshots, generic operation dispatch, budget bookkeeping, and managed publication.
5. Workspace-sufficient execution performs no hidden heap growth. Required numerical copies and initialization remain counted.
6. The object links through the minimal embedding contract without requiring the fat managed host.
7. Allowed mathematical and memory helpers are explicit. A necessary `sqrt`, libm operation, or `memmove` is not automatically a managed-runtime dependency.
8. Unsupported lowering or contract violations produce explicit diagnostics, never a silent managed fallback.
9. Both managed and unmanaged callers reuse the shared semantic plan and numerical emission machinery.
10. New results identify the unmanaged contract and do not rewrite the interpretation of historical managed measurements.

The immediate deliverable is an updated coverage inventory and a fixed-workspace version of the already demonstrated complete 3mm export, followed by the missing reductions and cell-access lowerings. C parity remains the goal, not an assumption about what removing the managed adapter will achieve.
