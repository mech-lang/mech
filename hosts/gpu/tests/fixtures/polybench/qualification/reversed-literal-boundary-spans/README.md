# Copy literal map complements with exact fixed spans

A fixed-grid map whose source paths either preserve the corresponding input cell or emit a literal can initialize its private result with one copy and fill the proved literal rectangles directly. Exact current shape and span checks protect the copy. A decline enters the existing checked map with the same already allocated result. That preserves allocation order, error origins and the complete source fallback.

ADI reaches forty boundary maps on the recorded input. The generic traversal performed 16,000 cell predicate evaluations. The new path copies forty complete matrices and writes 1,440 literal cells in their two boundary spans. ADI makes 180 requests and reaches a peak heap payload of 16,160 B. The compact entry is 93,896 B and its stack frame is 15,440 B. [Executed work](executed-work.json) · [Warm profiles before](previous-profile.json) and [after](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| ADI, focused | Complete call | 3.467× | 3.112× | +11.40% |
| ADI, confirmation | Complete call | 3.494× | 3.136× | +11.42% |
| ADI, integration | Complete call | 3.526× | 3.151× | +11.88% |
| Optimization geometric mean | Complete call | 1.401× | 1.354× | +3.45% |
| ADI, focused | Compiled entry | 3.569× | 3.117× | +14.53% |
| ADI, confirmation | Compiled entry | 3.560× | 3.147× | +13.13% |
| ADI, integration | Compiled entry | 3.530× | 3.151× | +12.03% |
| Optimization geometric mean | Compiled entry | 1.277× | 1.257× | +1.59% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 7/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

ADI is the sole changed Object and timing worker. Complete-call SYR2K and TRMM and compiled-entry Trisolv crossed parity between byte-identical workers in the full suite. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All thirty programs reproduce the preceding compiler's output bits in original and decoded form and pass strict C qualification. The independent fixed-grid witness checks two rectangular shapes, nonfinite payloads, signed zeros, alternative current extents, exact allocation counts, bounded arenas and allocation denial. The revised shape-decline path reproduces the prior allocation sequence in that witness. [Qualification](qualification.json) · [Fixed rectangle checks](literal-edges.json) · [ADI phase checks](phase-edges.json)
