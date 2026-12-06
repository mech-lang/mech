# Finish linked matrix-vector products in registers

The compact compiler reuses its source proof for product epilogues and writes the finished column directly. Adjacent outputs of the transposed product occupy SIMD lanes. The forward product shares the right stream across ordered scalar rows. Both reuse the ordered dot emitter and perform the original epilogue operations after each completed sum. Current single-column and exact peer shapes are checked. Wider products and bounded storage retain the checked source route.

For GEMVER the two completed products feed three and two pointwise operations. Finishing in registers removes five vector passes, or 200 intermediate cell stores and 200 matching reads on the recorded input. Per reduction term across four outputs, the transposed path uses 12 instructions in place of 26, and the forward path uses 19 in place of 24. Payload requests remain three with a 13,440-byte peak. Entry code grows from 21,744 to 24,472 bytes and its frame grows from 880 to 896 bytes. [Executed work and storage](executed-work.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| GEMVER, focused | Complete call | 2.691× | 2.329× | +15.53% |
| GEMVER, full suite | Complete call | 2.792× | 2.103× | +32.77% |
| GEMVER, confirmation | Complete call | 2.442× | 2.074× | +17.78% |
| Optimization geometric mean | Complete call | 1.713× | 1.676× | +2.20% |
| GEMVER, focused | Compiled entry | 2.175× | 1.670× | +30.25% |
| GEMVER, full suite | Compiled entry | 2.432× | 1.795× | +35.43% |
| GEMVER, confirmation | Compiled entry | 2.270× | 1.790× | +26.83% |
| Optimization geometric mean | Compiled entry | 1.704× | 1.676× | +1.71% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 4/15 | 4/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

The standalone SIMD comparison had mixed timings and inserted a spill reload in the producer's paired loop. The wider dynamic selection preserved GEMVER's gain and regressed SYMM's complete call in its focused run. The final selector enables dynamic shapes in connected product chains and admits standalone expressions with a statically single-column result. This yields the same fused GEMVER Object as the wider trial and restores both SYMM and SYR2K Objects and timing workers to their previous hashes. [Comparison and selection evidence](selection-evidence.json)

GEMVER is the only changed Object. Its six speedup intervals and the aggregate complete-call interval exclude zero. The aggregate compiled-entry interval includes zero. Each stage uses 24 balanced observations per program per arm. [Matched scores](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All 30 programs pass strict C qualification in original and decoded form and match the preceding compiler's recorded bits. Linked GEMVER checks cover odd, empty and rectangular shapes, singleton broadcasting, multiple right-hand-side columns, alternate product ranks, aliases, cancellation, signed zeros, distinct NaNs, infinities and bounded denial. A separate statically sized column checks subtraction and division with original and decoded inputs. [Program qualification](qualification.json) · [GEMVER edge checks](phase-edges.json) · [Fixed-column witness](fixed-column-witness.json)
