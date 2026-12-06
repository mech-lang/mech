# Carry rank updates into their ordered column products

The compact compiler composes a closed rank-update region with its transposed and forward products when the result of the first product supplies the second and only the final result escapes. It checks current matrix and column extents against the selected shape. A compiler-owned invocation-local bank holds the updated matrix and the intermediate column. The first dot consumes each updated matrix cell as it is computed, and both reductions keep their source order and pointwise operand order. Bounded calls and mismatched shapes use the original checked compact path.

For GEMVER this removes the first reread of 1,600 updated cells and replaces two intermediate heap allocations with 13,120 bytes of private numerical storage. The updated matrix and column are fully written before their later reads. Heap requests drop from three to one and peak heap payload falls from 13,440 to 320 bytes. [Executed work](executed-work.json) · [Warm profiles before](previous-profile.json) and [after](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| GEMVER, focused | Complete call | 2.162× | 1.414× | +52.85% |
| GEMVER, integration | Complete call | 2.221× | 1.488× | +49.25% |
| GEMVER, confirmation | Complete call | 2.053× | 1.447× | +41.92% |
| Optimization geometric mean | Complete call | 1.459× | 1.438× | +1.47% |
| GEMVER, focused | Compiled entry | 1.804× | 1.288× | +40.00% |
| GEMVER, integration | Compiled entry | 1.686× | 1.023× | +64.82% |
| GEMVER, confirmation | Compiled entry | 1.796× | 1.092× | +64.45% |
| Optimization geometric mean | Compiled entry | 1.377× | 1.367× | +0.76% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

GEMVER is the sole changed Object. The other fourteen optimization timing workers are byte-identical within the full suite. Trisolv's compiled-entry ratio moved from 0.982× to 1.036× with identical workers. The separate rank-seed and paired-bank comparisons had inconclusive speedup intervals on both boundaries. [Matched measurements](scores.json) · [Trial summary](trial-summary.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All thirty original and decoded Objects pass strict C qualification and reproduce the preceding compiler's output bits. The linked checks cover rectangular, empty, aliased and mismatched geometry, the signed-zero and nonfinite inputs, and bounded failures. When the updated matrix escapes, the connected private-bank transformation declines the region. [Qualification](qualification.json) · [Linked edge checks](phase-edges.json) · [Rectangular witness](rectangular-witness.json) · [Escaping matrix witness](escaping-witness.json)
