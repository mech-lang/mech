# Copy and bound rectangular shadow seeds in one traversal

Previous compiler `79a4cd555ad9544bacc5490d1492f20c57acdce3`.

The compact compiler carries the original pointers into the closed numerical phase when a checked packed magnitude scan can initialize an entire private output group. Every source and destination span is admitted before copying. Each loaded pack supplies both the stored seed and the existing inclusive magnitude calculation. The scan initializes each seed even when the magnitude exceeds the bound.

On a capture admission miss, the original source views are still current. The entry abandons its unpublished owners and uses its existing checked compiled replay. Finite growth bounds, arithmetic order, source accounting and publication follow the existing compact contracts. The compiler selects the path from geometry and the closed rectangular map proof.

The reached seed loops have 225 groups of eight cells in FDTD 2D. The linked complete-call worker eliminates all three staging copy calls and a 14,400-byte read over the seeds. Each source load still supplies the private store. [Linked work audit](seed-copy-work.json)

Only FDTD 2D's timed Objects and timing workers changed. All 30 programs pass the strict C output checks and match the previous compiler bit for bit in original and decoded form. Linked checks cover skipped and repeated steps, signed zero, NaNs, aliasing, allocation refusal and invalid shapes. Alternate 7×9 and 8×9 programs cover packed tails and magnitudes just below, at and just above the inclusive bound. [Suite qualification](qualification.json) · [Checked boundaries](phase-edges.json) · [Alternate spans](alternate-seed-edges.json)

| FDTD 2D across four development sweeps | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.9918× | 0.9590× | +3.41% | +1.39% to +5.30% |
| Compiled entry | 0.9645× | 0.9345× | +3.21% | +1.21% to +5.31% |

## Nine planned optimization sweeps

**14/15 complete-call wins and 14/15 compiled-entry wins.** Each sweep retimes the previous compiler, candidate and strict C in 24 balanced triples per program and timing boundary. Each ratio of medians receives equal weight in the geometric pooling. A win is a pooled unrounded ratio strictly below 1.0.

| Program | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-2d | 1.0047× | 0.8881× |
| gemver | 0.9993× | 0.7158× |
| fdtd-2d | 0.9792× | 0.9412× |
| floyd-warshall | 0.9441× | 0.9493× |
| adi | 0.9301× | 0.9320× |
| symm | 0.8863× | 0.8511× |
| heat-3d | 0.8735× | 0.8500× |
| jacobi-1d | 0.8431× | 0.8427× |
| ludcmp | 0.8405× | 0.9219× |
| gesummv | 0.7782× | 0.8498× |
| trisolv | 0.7586× | 1.0091× |
| trmm | 0.7403× | 0.6080× |
| syr2k | 0.7275× | 0.8265× |
| syrk | 0.6993× | 0.7509× |
| lu | 0.6858× | 0.6921× |
| **Geometric mean** | **0.8393×** | **0.8348×** |

[Plans](parity-confirmation/plan.json) · [Pooled scores](parity-confirmation/pooled.json) · [Matched development scores](scores.json)

Jacobi 2D is the remaining complete-call gap. TRISOLV is the remaining compiled-entry gap. In each comparison the previous and candidate timing workers for these programs are byte-identical. The FDTD 2D change is retained for its measured improvements on both boundaries.

Compiler selection used only the optimization set. The parity holdout is retimed after the selected compiler is published and both optimization counts reach 15/15.
