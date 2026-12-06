# Stream stencil pairs across SIMD lanes

The compiler arranges a proved vector interior as two contiguous halves, one per SIMD lane. The first and last producer pairs supply the neighbor values where the halves meet. The consumer uses those endpoints and the streamed interior, preserving the original arithmetic in each cell. The compiler transposes the private register layout at entry and publication. The layout selection uses the proved number of pairs and the estimated number of lane transfers.

Jacobi 1D executes the same 56 paired additions and 28 paired multiplies per step. Its numerical loop body shrinks from 127 to 103 instructions, removing 600 extract shuffles and 480 net body instructions over 20 steps. These counts exclude the entry and exit transposes and the surrounding state checks. The private phase frame drops from 256 to 240 bytes. The strict C controls use the same 1,380-byte kernel on both boundaries, with fully unrolled scalar sweeps and a single loop backedge. [Executed work](executed-work.json) · [Previous phase](previous-phase.s.txt) · [Current phase](current-phase.s.txt) · [Strict C kernel](strict-c-kernel.s.txt)

| Jacobi 1D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 2.042× | 2.041× | +0.05% |
| Focused | Compiled entry | 1.750× | 1.668× | +4.92% |
| Confirmation 1 | Complete call | 2.041× | 1.834× | +11.29% |
| Confirmation 1 | Compiled entry | 1.585× | 1.459× | +8.64% |
| Confirmation 2 | Complete call | 2.002× | 1.833× | +9.22% |
| Confirmation 2 | Compiled entry | 1.565× | 1.653× | -5.30% |
| Confirmation 3 | Complete call | 2.082× | 1.918× | +8.55% |
| Confirmation 3 | Compiled entry | 1.668× | 1.541× | +8.24% |
| First full run | Complete call | 2.093× | 2.047× | +2.24% |
| First full run | Compiled entry | 1.638× | 1.456× | +12.53% |
| Full repeat | Complete call | 2.183× | 2.181× | +0.10% |
| Full repeat | Compiled entry | 1.697× | 1.498× | +13.28% |
| Precision 1 | Complete call | 2.261× | 2.261× | +0.00% |
| Precision 1 | Compiled entry | 1.521× | 1.520× | +0.06% |
| Precision 2 | Complete call | 2.683× | 2.525× | +6.25% |
| Precision 2 | Compiled entry | 1.542× | 1.583× | -2.59% |
| Precision 3 | Complete call | 2.135× | 2.091× | +2.14% |
| Precision 3 | Compiled entry | 1.727× | 1.728× | -0.06% |
| Precision 4 | Complete call | 2.363× | 2.045× | +15.57% |
| Precision 4 | Compiled entry | 1.583× | 1.667× | -5.04% |
| Pooled | Complete call | 2.181× | 2.069× | +5.41% |
| Pooled | Compiled entry | 1.626× | 1.575× | +3.26% |

Across ten fresh matches, the complete-call median improved in nine comparisons and tied in one. The pooled 95% intervals are −1.46% to +9.31% for complete calls and −2.06% to +9.70% for compiled entry. Both intervals include zero. The layout was retained based on the repeated complete-call direction, the verified reduction in executed work and exact results across admitted shapes. [Pooled timings](pooled-jacobi.json) · [Precision plan](precision-plan.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.011× | 0.954× | 10/15 | 8/15 | 8/15 |
| Optimization, full repeat | 1.006× | 0.954× | 10/15 | 8/15 | 8/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

Jacobi 1D is the sole changed Object and timed executable. LUDCMP crossed 1× on compiled entry in the full repeat between byte-identical executables.

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.181× | 1.498× |
| adi | 1.500× | 1.564× |
| gemver | 1.477× | 1.081× |
| jacobi-2d | 1.240× | 1.114× |
| fdtd-2d | 1.148× | 1.114× |
| symm | 0.982× | 0.920× |
| floyd-warshall | 0.952× | 0.959× |
| ludcmp | 0.915× | 1.007× |
| heat-3d | 0.914× | 0.861× |
| syr2k | 0.903× | 0.850× |
| trisolv | 0.869× | 1.0002× |
| syrk | 0.835× | 0.638× |
| trmm | 0.720× | 0.599× |
| lu | 0.691× | 0.674× |
| gesummv | 0.625× | 0.941× |

All 30 programs pass strict C qualification and match the previous output bits in original and decoded form. Linked checks cover zero and multiple sweeps, signed zeros, NaNs, overflow, aliases, shape mismatch and four heap configurations. Ten alternate row and column stencil programs pass 960 comparisons, covering multiple lengths, different coefficients, a repeated consumer and a stride-two counter. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate stencils](alternate-stencils.json)
