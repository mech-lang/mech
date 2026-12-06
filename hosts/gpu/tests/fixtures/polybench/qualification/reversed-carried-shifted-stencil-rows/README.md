# Carry adjacent rows alongside shifted stencil reads

A finite stencil window can carry an immutable row even when the same bank supplies other shifted streams. The earlier row must have a single stream so its address induction disappears with its loads. A matching stream on the next row supplies the values for the following iteration. The writable destination stays disjoint from this input, and the checked window handles failed admission.

Each reached forward and backward row in Jacobi 2D loads 43 vectors, down from 57. The two sweeps read 241,920 fewer input bytes per call after counting the seed rows. The kernel retains the source addition order and moves the carried packs in registers. Its code grows from 3,284 to 3,388 bytes with a 112-byte frame. The sampled row bodies have zero stack accesses. [Executed work](executed-work.json) · [Previous phase](previous-phase.s.txt) · [Current phase](current-phase.s.txt) · [Previous samples](previous-profile.json) · [Current samples](current-profile.json)

| Jacobi 2D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.213× | 1.161× | +4.46% |
| Focused | Compiled entry | 1.097× | 1.031× | +6.38% |
| Confirmation | Complete call | 1.186× | 1.149× | +3.24% |
| Confirmation | Compiled entry | 1.096× | 0.984× | +11.41% |
| First full run | Complete call | 1.157× | 1.141× | +1.41% |
| First full run | Compiled entry | 1.098× | 1.046× | +4.95% |
| Full repeat | Complete call | 1.207× | 1.158× | +4.22% |
| Full repeat | Compiled entry | 1.121× | 1.041× | +7.67% |
| Pooled | Complete call | 1.190× | 1.152× | +3.32% |
| Pooled | Compiled entry | 1.103× | 1.026× | +7.57% |

The pooled ratios give equal weight to four fresh matches. The 95% matched-triple speedup intervals are +1.11% to +5.79% for complete calls and +6.13% to +8.90% for compiled entry. Jacobi 2D compiled entry was below 1× in 1 of the four matches. [Pooled timings](pooled-jacobi.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.980× | 0.936× | 10/15 | 9/15 | 9/15 |
| Optimization, full repeat | 0.983× | 0.913× | 10/15 | 10/15 | 9/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

Jacobi 2D is the sole changed Object and timed worker in both full comparisons. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 1.948× | 1.402× |
| adi | 1.401× | 1.402× |
| gemver | 1.333× | 1.104× |
| jacobi-2d | 1.158× | 1.041× |
| fdtd-2d | 1.033× | 0.985× |
| trmm | 0.985× | 0.552× |
| floyd-warshall | 0.948× | 0.952× |
| trisolv | 0.941× | 1.130× |
| heat-3d | 0.911× | 0.867× |
| ludcmp | 0.892× | 0.968× |
| syr2k | 0.886× | 0.797× |
| symm | 0.833× | 0.815× |
| syrk | 0.798× | 0.617× |
| lu | 0.689× | 0.672× |
| gesummv | 0.611× | 0.860× |

All 30 programs pass strict C qualification and reproduce the preceding output bits in original and decoded form. The stencil checks cover skipped, first and repeated sweeps, signed zeros, distinct NaNs, changed shape, aliasing and bounded denial. Four independent odd and even five-point grids check exact finite output bits against a scalar recurrence and compare the two compilers across exceptional inputs and bounded heaps. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate grids](alternate-row-edges.json)
