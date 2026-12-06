# Fuse paired right-transpose products into selected rows

A closed rectangular row selection can consume two private ordered right-transpose products and a pointwise expression. The compiler checks the current operand spans, common dimensions, both one-based range endpoints and any declared row constraint. Each selected cell keeps both source-ordered dots and the original pointwise operand order. The other cells copy the source suffix. Bounded workspaces use the original allocation and error order.

On SYR2K, the two dots are computed at 465 selected cells. Dot results fall from 1,800 to 930, removing 17,400 individual products at the recorded term count. Both 600-cell transpose passes disappear. The original five pointwise operations run at the selected cells and the 435 remaining cells copy the old matrix. Payload requests drop from four to one and peak payload drops from 19,200 to 7,200 bytes. The entry grows from 18,500 to 20,444 bytes with a 2,688-byte outlined numerical function and 32 additional stack bytes in the entry. [Executed work](executed-work.json) · [Previous profile](previous-profile.json) · [Current profile](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| SYR2K, focused | Complete call | 1.332× | 0.915× | +45.66% |
| SYR2K, full suite | Complete call | 1.277× | 0.897× | +42.38% |
| SYR2K, confirmation | Complete call | 1.281× | 0.875× | +46.45% |
| Optimization geometric mean | Complete call | 1.633× | 1.598× | +2.19% |
| SYR2K, focused | Compiled entry | 1.320× | 0.843× | +56.57% |
| SYR2K, full suite | Compiled entry | 1.281× | 0.841× | +52.41% |
| SYR2K, confirmation | Compiled entry | 1.216× | 0.825× | +47.35% |
| Optimization geometric mean | Compiled entry | 1.653× | 1.557× | +6.15% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 6/15 | 5/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

SYR2K is below strict C on both clocks in all three campaigns. Its speedup intervals and the full-set compiled-entry interval exclude zero. The full-set complete-call interval includes zero. The other fourteen optimization programs retain byte-identical Objects and timing workers. Each timing campaign uses 24 balanced observations per program per arm. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All thirty original and decoded Objects match the previous compiler’s output bits and pass strict C qualification. Linked SYR2K tests cover odd and singleton dimensions, empty dots, aliased inputs, signed zeros, NaN payloads, infinities, changed range, shape failure and bounded allocation denial. The independent witness selects the strict lower triangle of two products with four distinct roots, different scales and a separate suffix matrix. [Qualification](qualification.json) · [SYR2K edge checks](phase-edges.json) · [Independent pair witness](independent-products.json)
