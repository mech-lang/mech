# Enter masked rectangles from fresh collection initialization

A masked rectangle with a unique initialization edge attempts the checked whole-map body from that edge. The ordinary header serves replay and its source latch. The initial attempt sees an empty builder without joining the partially populated builders from ordinary visits. Source retirement follows the original header-to-exit edge on success, and checked failures retain the header's error origin.

ADI reaches four such headers and 1,440 selected rows per measured call. The entry grows from 95,804 to 101,904 bytes, and the stack frame falls from 14,752 to 14,448 bytes. Scalar stack instructions account for 59.1% of the preceding entry's samples and 41.1% of this entry's samples. These are timer samples matched to the qualified native Objects. [Executed work](executed-work.json) · [Stack traffic](stack-traffic.json)

| ADI run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.479× | 1.400× | +5.70% |
| Focused | Compiled entry | 1.482× | 1.383× | +7.14% |
| Confirmation | Complete call | 1.475× | 1.395× | +5.72% |
| Confirmation | Compiled entry | 1.462× | 1.394× | +4.87% |
| First full run | Complete call | 1.504× | 1.416× | +6.24% |
| First full run | Compiled entry | 1.491× | 1.414× | +5.49% |
| Full repeat | Complete call | 1.473× | 1.404× | +4.96% |
| Full repeat | Compiled entry | 1.489× | 1.441× | +3.34% |
| Pooled | Complete call | 1.483× | 1.404× | +5.65% |
| Pooled | Compiled entry | 1.481× | 1.408× | +5.20% |

The pooled ratios give equal weight to the four fresh matches. The 95% matched-triple intervals for speedup are +4.56% to +6.95% for complete calls and +4.05% to +6.16% for compiled entry. [Pooled timing](pooled-adi.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.997× | 0.956× | 10/15 | 8/15 | 8/15 |
| Optimization, full repeat | 0.997× | 0.936× | 10/15 | 9/15 | 9/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

ADI is the only changed Object and timing executable. LUDCMP crossed 1× on compiled entry between byte-identical executables in the first full run. The other 15 programs retain the frozen timing reference. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.349× | 1.523× |
| gemver | 1.476× | 1.116× |
| adi | 1.404× | 1.441× |
| jacobi-2d | 1.220× | 1.109× |
| fdtd-2d | 1.167× | 1.131× |
| syr2k | 0.955× | 0.839× |
| floyd-warshall | 0.948× | 0.957× |
| heat-3d | 0.921× | 0.888× |
| ludcmp | 0.884× | 0.990× |
| trisolv | 0.873× | 1.167× |
| syrk | 0.838× | 0.561× |
| trmm | 0.792× | 0.519× |
| symm | 0.768× | 0.865× |
| lu | 0.700× | 0.681× |
| gesummv | 0.599× | 0.849× |

All 30 programs pass strict C qualification and reproduce the previous output bits in original and decoded form. Independent linked maps exercise selected rows, cold ordinary replay, changed geometry, signed zero, NaNs, infinities and allocation refusal. ADI checks include zero and repeated steps, aliases and bounded heaps. [Full qualification](qualification.json) · [Map checks](row-edges.json) · [ADI phase checks](phase-edges.json)
