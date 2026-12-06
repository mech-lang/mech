# Fuse connected scalar matrix operations

A scaled matrix with an exact, sole-use binary consumer can compute its multiplication in the consumer's packed cell traversal. The selected route recognizes consecutive scale-and-combine pairs connected by a sole-use accumulator. It verifies current spans and geometry, reuses the existing last-use destination proof, and keeps the source multiplication, operand orders and rounding. Bounded heaps and mismatched geometry run the checked source sequence.

In SYR2K this eliminates two separate 900-cell scale passes, including 1,800 intermediate stores and 1,800 corresponding loads. The call makes four payload requests totaling 24,000 B, down from five totaling 31,200 B. Peak heap payload stays at 19,200 B. Entry code grows from 16,848 B to 18,428 B with the checked routes included.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| SYR2K, focused | Complete call | 1.538× | 1.443× | +6.62% |
| SYR2K, integration | Complete call | 1.621× | 1.484× | +9.23% |
| Optimization geometric mean | Complete call | 1.754× | 1.779× | -1.40% |
| SYR2K, focused | Compiled entry | 1.569× | 1.350× | +16.19% |
| SYR2K, integration | Compiled entry | 1.613× | 1.406× | +14.77% |
| Optimization geometric mean | Compiled entry | 1.789× | 1.783× | +0.33% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 5/15 | 4/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Two broad comparisons improved SYR2K and slowed SYMM and SYRK complete calls. The single-pair forms grew entry code by 704 B and 952 B respectively. The hot product instruction mix remained comparable. The complete-call regression's exact attribution remains unresolved. The connected selection preserves the winning SYR2K Object byte for byte and restores every other Object and complete-call worker to its preceding hash.

SYRK reaches 0.996× C on complete calls with an identical worker. The assembled set's two intervals overlap zero, and SYR2K improves on both clocks in both matches. Each timed stage uses 24 balanced observations per program per arm.

All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler's output bits. Extra linked checks include row, column and singleton broadcasting, aliased inputs, signed zeros, nonfinite operands and scale, cancellation, geometry errors and bounded allocation failures.
