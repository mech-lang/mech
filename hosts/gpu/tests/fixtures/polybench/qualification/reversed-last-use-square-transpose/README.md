# Reuse dead matrices across square transposes

A standalone transpose of an even fixed square can move its source backing to the result. The compiler proves the final payload use, and the heap supplies an exclusive owner with matching capacity. The SIMD schedule exchanges opposing two-by-two tiles after loading both. Diagonal tiles exchange just their two off-diagonal cells. Shared backing, borrowed inputs and bounded allocation use the existing materialized transpose.

ADI reuses 19 of 20 matrices at source site 294 and all 20 at site 535. The first site starts with a borrowed matrix. The transpose at site 293 has a source that survives the sweep. Across the recorded call, allocation requests fall from 180 to 141 and requested payload from 454,400 to 329,600 bytes. Peak payload is 16,160 bytes in both builds. The code grows from 94,628 to 95,804 bytes and the stack frame from 14,720 to 14,752 bytes. [Executed work](executed-work.json) · [Timed entry profiles](admitted-entry-profile.json)

| ADI run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.540× | 1.505× | +2.28% |
| Focused | Compiled entry | 1.524× | 1.477× | +3.18% |
| Confirmation | Complete call | 1.526× | 1.476× | +3.38% |
| Confirmation | Compiled entry | 1.514× | 1.473× | +2.81% |
| First full run | Complete call | 1.534× | 1.484× | +3.34% |
| First full run | Compiled entry | 1.530× | 1.491× | +2.58% |
| Full repeat | Complete call | 1.522× | 1.478× | +3.00% |
| Full repeat | Compiled entry | 1.566× | 1.491× | +5.03% |
| Pooled | Complete call | 1.530× | 1.486× | +3.00% |
| Pooled | Compiled entry | 1.533× | 1.483× | +3.39% |

The pooled ratios give equal weight to four fresh matches. The 95% matched-triple intervals for speedup are +1.42% to +4.33% for complete calls and +2.24% to +5.02% for compiled entry. [Pooled timing](pooled-adi.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.998× | 0.967× | 10/15 | 9/15 | 9/15 |
| Optimization, full repeat | 0.992× | 0.960× | 10/15 | 9/15 | 9/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

ADI is the sole changed Object and timing worker across the 15 optimization programs. The other 15 programs retain their frozen timing reference. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.151× | 1.702× |
| adi | 1.478× | 1.491× |
| gemver | 1.380× | 1.115× |
| jacobi-2d | 1.259× | 1.102× |
| fdtd-2d | 1.174× | 1.172× |
| syr2k | 0.936× | 0.829× |
| floyd-warshall | 0.933× | 0.950× |
| heat-3d | 0.910× | 0.880× |
| trisolv | 0.889× | 1.125× |
| ludcmp | 0.884× | 0.971× |
| syrk | 0.828× | 0.649× |
| trmm | 0.824× | 0.577× |
| symm | 0.761× | 0.943× |
| lu | 0.688× | 0.662× |
| gesummv | 0.615× | 0.840× |

All 30 benchmarks pass strict C qualification and reproduce the previous output bits in original and decoded form. Linked transpose cases check borrowed and shared arrays, multiple squares, an odd square, a rectangle, exact sign and NaN bits, invalid shapes and allocation refusal. The ADI checks cover zero and multiple trips, alternate domains, borrowed aliases and four allocation modes. [Full qualification](qualification.json) · [Transpose checks](transpose-edges.json) · [ADI phase checks](phase-edges.json)
