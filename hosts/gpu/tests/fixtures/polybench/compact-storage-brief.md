# Compact PolyBench compiler brief

Compile the 30 unchanged MINI/F64 Mech programs. Infer storage requirements from their operators, shapes, ownership, aliases, uses and lifetimes. A caller supplies application inputs and receives application outputs. Internal matrices and their layouts are compiler decisions. The target is a holdout geometric mean below 1× strict C.

The optional caller-workspace API uses the compiler's capacity calculation. The ordinary entry chooses storage automatically. The compiler must preserve checked geometry and arithmetic, simultaneous reads, source-order failure and ordinary fallback. Choose transformations on the fixed optimization 15, qualify original and decoded artifacts on all 30, and freeze the selected compiler and workers before timing the holdout.

## Implementation ledger

| Requirement | Delivered scope | Outstanding scope |
|---|---|---|
| Eliminate intermediates and use registers | The compiler fuses sole-use pointwise epilogues into ordered product stages, stores the connecting matrix once, and computes one triangle of a source-proved symmetric product. | Extend fusion to other admitted producer/consumer graphs. |
| Plan bounded storage and reuse by lifetime | The product planner computes shapes, alignment, live intervals, stack offsets and slot reuse. Its ordinary entry checks runtime shapes and handles larger requirements dynamically. | Extend these proofs to additional graphs and remove allocation helpers where lifetimes are provable. |
| Place outputs and reuse private banks | Direct final-output entry for 2mm, 3mm, Doitgen and GEMM. Gram–Schmidt saves the old exclusive residual cells while computing and restores them on a checked miss. Durbin updates the reflected vector in its exclusive bank. Deriche uses private stack staging for proved row generators. | Additional output geometries and recurrent programs still allocate storage. |
| Checked numerical loops | Cholesky uses a paired multiply and an ordered sum for contiguous row prefixes. The compiler proves consecutive horizontal updates in Seidel 2D, keeps overlapping cells in registers, and forwards the value just stored. | A continuing Seidel interior cell executes 24 native instructions. The strict C loop executes 19. |
| Earlier compact implementation handoff | A1–A3 covered measured live-out validation, bounded workspace, and the first three same-object workspace controls. B0–B4 covered phase diagnostics, Cholesky, Gram–Schmidt, Durbin and Deriche. | The corrected automatic-storage objective continues beyond these examples. |
| Correctness and measurement | All 30 programs qualified in source and decoded form and have both complete-call and compiled-entry measurements at the frozen integration of horizontal row updates. Four optimization programs have paired direct-output measurements across both builds. | Repeat the paired measurements on fresh compiler baselines at future assembled milestones. |

[Product storage evidence](qualification/reviewed-automatic-product-storage/README.md) · [Epilogue](qualification/fused-product-epilogue/README.md) · [Gram–Schmidt](qualification/transactional-projection-storage/README.md) · [Durbin](qualification/reflected-bank-reuse) · [Deriche](qualification/closed-row-generator-work/README.md)

## Timing contract

| Measurement | Mech clock | Strict C clock |
|---|---|---|
| Complete call | Start with external inputs available. Charge ABI binding, result and heap setup, required allocation, generated computation and final reclamation. | Start with external inputs available. Charge allocation of owned outputs and private scratch, the unmodified upstream computation and the corresponding frees. Published mutable input arrays may be updated in place. |
| Direct-output kernel (additional comparison) | Time the complete direct entry with typed inputs and the visible destination ready. Keep geometry guards, compiler-assigned scratch, initialization and the entire numerical computation inside. | Time the published kernel with its declared buffers ready. Its internal work and local scratch remain inside. |
| Inner compiled entry | Time the complete ordinary entry with descriptors and heap context ready. The entry still constructs its owned outputs. | Time the published kernel. |

Keep the two primary timing histories independent. The primary inner measurement times the whole generated entry with the host prepared. Report additional direct-output measurements in their own table containing only supported programs. Compare each boundary with a freshly measured previous compiler and its corresponding C control. Report previous Mech/C, new Mech/C, speedup percentage and uncertainty. Publish the equal-weight geometric mean for a partition only when all 15 members have matched observations at that boundary. Compute and validate all actual results before freeing their storage. No numerical intermediates are prepared outside either clock.

Track the count of programs with an unrounded complete-call Mech/C ratio below 1.0 in each 15-program partition. Record both compiler counts and name the current winners. Track the compiled-entry count separately. The latest full report covers both timing boundaries for all 30 programs. Each partition is sorted by its current complete-call Mech/C ratio. Direct-output comparisons have their own four-row table. Run `python3 verify.py` in the report directory to check both primary measurements and the direct-output observations against the retained worker identities and process output.

[Latest complete-call and compiled-entry timings](qualification/complete-and-inner-horizontal-rows/README.md) · [Paired Seidel confirmation](qualification/horizontal-row-and-projection-training/seidel-2d/README.md) · [Executed instructions](qualification/row-run-and-projection-work/README.md) · [Earlier row-fold and window timings](qualification/complete-and-inner-windows-row-dots/README.md) · [Cholesky and Seidel training confirmations](qualification/window-and-fold-training) · [Earlier product and projection timings](qualification/complete-and-inner-product-projection/README.md) · [Four-program training confirmations](qualification/product-projection-training) · [Earlier row-generator integration](qualification/complete-and-inner-deriche/README.md)
