# Carry adjacent immutable rows in finite windows

A finite row window can read two consecutive rows from an input bank at the same column offsets. The compiler loads the earlier row at entry and carries the later row into the next iteration. The input bank is disjoint from the writable destination. Eligibility is limited to one carried row of up to sixteen packs and at least four reached rows. The existing checked schedule handles failed admission.

The reached electric and magnetic loops in FDTD 2D read 169,920 fewer bytes from input arrays per call after counting the seed rows. The paired arithmetic and scalar tails retain source order. The backedges move the retained packs in registers. The phase grows from 4,656 to 4,872 bytes and its stack frame grows from 176 to 208 bytes. The sampled row bodies have zero stack accesses in both builds. [Executed work](executed-work.json) · [Previous phase](previous-phase.s.txt) · [Current phase](current-phase.s.txt) · [Previous samples](previous-profile.json) · [Current samples](current-profile.json)

| FDTD 2D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.112× | 1.037× | +7.18% |
| Focused | Compiled entry | 1.106× | 0.997× | +10.89% |
| Confirmation | Complete call | 1.119× | 1.030× | +8.71% |
| Confirmation | Compiled entry | 1.114× | 1.015× | +9.70% |
| First full run | Complete call | 1.120× | 1.012× | +10.64% |
| First full run | Compiled entry | 1.123× | 1.009× | +11.33% |
| Full repeat | Complete call | 1.111× | 1.015× | +9.42% |
| Full repeat | Compiled entry | 1.138× | 0.994× | +14.54% |
| Pooled | Complete call | 1.115× | 1.023× | +8.98% |
| Pooled | Compiled entry | 1.120× | 1.004× | +11.60% |

The pooled ratios give equal weight to four fresh matches. The 95% matched-triple speedup intervals are +7.23% to +11.50% for complete calls and +9.33% to +13.82% for compiled entry. FDTD 2D compiled entry was below 1× in 2 of the four matches. [Pooled timings](pooled-fdtd.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.998× | 0.955× | 9/15 | 9/15 | 8/15 |
| Optimization, full repeat | 0.967× | 0.940× | 10/15 | 9/15 | 8/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

FDTD 2D is the sole changed Object and timed worker in both full comparisons. In the repeat it added one compiled-entry win against the freshly timed previous compiler. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.001× | 1.701× |
| gemver | 1.422× | 1.105× |
| adi | 1.397× | 1.422× |
| jacobi-2d | 1.249× | 1.137× |
| fdtd-2d | 1.015× | 0.994× |
| floyd-warshall | 0.941× | 0.941× |
| ludcmp | 0.913× | 1.030× |
| heat-3d | 0.904× | 0.880× |
| syr2k | 0.893× | 0.831× |
| syrk | 0.821× | 0.613× |
| trisolv | 0.786× | 1.020× |
| symm | 0.781× | 0.895× |
| trmm | 0.778× | 0.559× |
| lu | 0.722× | 0.668× |
| gesummv | 0.608× | 0.880× |

All 30 programs pass strict C qualification and reproduce the preceding output bits in original and decoded form. The FDTD checks cover skipped, first and repeated sweeps, signed zeros, distinct NaNs, changed shape, aliasing and bounded denial. Four independent odd and even grids check exact finite output bits against a scalar recurrence and compare the two compilers across exceptional inputs and bounded heaps. [Full qualification](qualification.json) · [FDTD phase checks](phase-edges.json) · [Alternate grids](alternate-row-edges.json)
