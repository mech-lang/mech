# Lower diagonal matrix selections to contiguous row spans

A closed rectangular F64 map with complementary axis comparisons can copy contiguous row spans from its two source matrices. The compiler proves that each arm reads the same coordinates as the destination. Runtime guards check the range origins, exact current shapes and disjoint destination before any copy. Other views resume the checked map. The span copies preserve every F64 bit.

For the recorded SYRK and SYR2K inputs, the emitted path replaces 900 cell selections with 30 row cutoffs. It copies 465 prefix cells and 435 suffix cells. The same native copy helper also serves private triangular seeds.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| SYR2K, focused | Complete call | 1.723× | 1.634× | +5.50% |
| SYRK, focused | Complete call | 1.151× | 1.008× | +14.17% |
| SYR2K, integration | Complete call | 1.724× | 1.581× | +9.04% |
| SYRK, integration | Complete call | 1.198× | 1.019× | +17.52% |
| Optimization geometric mean | Complete call | 2.544× | 2.505× | +1.57% |
| SYR2K, focused | Compiled entry | 1.695× | 1.502× | +12.90% |
| SYRK, focused | Compiled entry | 1.079× | 0.941× | +14.75% |
| SYR2K, integration | Compiled entry | 1.737× | 1.546× | +12.32% |
| SYRK, integration | Compiled entry | 1.098× | 0.949× | +15.76% |
| Optimization geometric mean | Compiled entry | 2.610× | 2.551× | +2.31% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 3/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

SYRK crosses compiled-entry parity in the focused and integration comparisons. Trisolv measures 0.986× C and 0.985× C on complete calls with identical Objects. The complete-call aggregate interval overlaps zero.

All thirty original and decoded compacts pass strict C output qualification and reproduce the preceding compiler’s output bits. Edge checks compare altered extents, aliased inputs, signed zeros, NaNs, cancellation and bounded allocation behavior. Only SYRK and SYR2K change Objects. Each timed stage uses 24 balanced observations per program per arm.
