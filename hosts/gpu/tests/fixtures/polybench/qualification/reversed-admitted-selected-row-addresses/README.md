# Share fixed row address bounds

A selected rectangular row can admit all reads with a fixed shift of its selector in one unsigned interval. Intersect the destination extent with each reached input extent after accounting for that shift. This guard proves the original integer index operation and the reached read address. Inputs with other index expressions keep their individual checks. Rows with the same pitch share the scaled ordinal.

The four reached ADI row bodies remove 16 separate bounds branches across their four sites, or 5,760 executions over the recorded input. Each still enters through the admitted row interval and the existing geometry and span checks. The emitted entry shrinks from 94,692 to 94,628 bytes and its frame from 14,816 to 14,720 bytes. [Work census](executed-work.json) · [Previous forward row](previous-row-1.s.txt) · [Current forward row](current-row-1.s.txt)

| ADI run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.538× | 1.526× | +0.79% |
| Focused | Compiled entry | 1.531× | 1.526× | +0.30% |
| Confirmation | Complete call | 1.534× | 1.523× | +0.71% |
| Confirmation | Compiled entry | 1.525× | 1.505× | +1.35% |
| First full run | Complete call | 1.526× | 1.520× | +0.33% |
| First full run | Compiled entry | 1.545× | 1.560× | -1.00% |
| Full repeat | Complete call | 1.532× | 1.522× | +0.70% |
| Full repeat | Compiled entry | 1.555× | 1.544× | +0.70% |
| Pooled | Complete call | 1.532× | 1.523× | +0.63% |
| Pooled | Compiled entry | 1.539× | 1.534× | +0.33% |

The pooled ratios give equal weight to the four matches. The 95% matched-triple intervals for speedup are −0.46% to +1.56% on complete calls and −0.64% to +1.54% on compiled entry. The bounds proof was retained for the verified reduction in executed branches and the four improvements in complete-call medians. [Pooled timing](pooled-adi.json)

Two measured publication alternatives removed 230,400 and 34,560 emitted copy bytes per call. Both produced slower ADI complete-call medians in focused and confirmation runs. The all-register variant also increased the entry frame to 14,976 bytes. [Publication trials](publication-trials.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.006× | 0.941× | 10/15 | 10/15 | 10/15 |
| Optimization, full repeat | 0.984× | 0.943× | 10/15 | 9/15 | 9/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

ADI is the only changed Object and timing worker. The latest sweep measured all 15 optimization programs on both clocks.

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.147× | 1.501× |
| adi | 1.522× | 1.544× |
| gemver | 1.400× | 1.057× |
| jacobi-2d | 1.215× | 1.110× |
| fdtd-2d | 1.140× | 1.151× |
| floyd-warshall | 0.946× | 0.943× |
| heat-3d | 0.910× | 0.881× |
| syr2k | 0.903× | 0.826× |
| syrk | 0.885× | 0.573× |
| ludcmp | 0.873× | 1.002× |
| trisolv | 0.829× | 0.960× |
| trmm | 0.823× | 0.618× |
| symm | 0.760× | 0.914× |
| lu | 0.681× | 0.691× |
| gesummv | 0.587× | 0.900× |

All 30 programs pass strict C qualification and match the previous output bits in original and decoded form. The 4-by-7 and 7-by-10 row tests cover both neighbor directions, failed lower and upper bounds, alternate input geometry, signed zeros, nonfinite values and four heap modes. They verify exact liveouts and matching failure origins in 176 linked comparisons. The linked ADI check reports 180 payload requests and 16,160 peak payload bytes in both builds. [Full qualification](qualification.json) · [Shifted-row checks](row-edge-checks.json) · [ADI checks](phase-edges.json)
