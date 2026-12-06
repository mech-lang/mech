# Reserve small private phase results in inline backing

A borrowed private phase can reserve its sole small result in the existing checked inline allocation. The entry requires the remaining banks to fit on the stack and enumerates every incoming F64 loan for the overlap check. The provisional owner carries zero source references during the phase. Failure releases it before checked replay. Success publishes the sole reference through the existing result handoff.

| Program | Previous entry code bytes | Current entry code bytes | Previous entry stack bytes | Current entry stack bytes |
|---|---:|---:|---:|---:|
| jacobi-1d | 960 | 928 | 480 | 464 |

The numerical phase is byte-identical in the original and decoded Objects. The result still accounts for one 240-byte payload request. The same-runtime census measured one system allocation before and zero after. A separate fresh complete-call comparison with that linkage gave 2.7879× to 2.1035× C, a 32.53% speedup. [Machine code evidence](reached-entry-work.json) · [Allocation census](allocation-census.json) · [Same-runtime complete calls](same-runtime-result.json)

## Matched results

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval | Below C |
|---|---|---:|---:|---:|---:|---:|
| jacobi-1d | Complete call | 1.9588× | 1.4893× | +31.53% | +20.65% to +46.73% | 0/4 |
| jacobi-1d | Compiled entry | 1.3411× | 0.9641× | +39.10% | +33.16% to +64.13% | 2/4 |

Each comparison times both Mech versions and strict C afresh. Each pooled estimate equally weights the ratios of the corresponding matched medians. [Matched observation results](scores.json) · [Pooled estimates](pooled-timings.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9418× | 0.8889× | 11/15 | 12/15 | 10/15 |
| First | Current | 0.9313× | 0.8612× | 12/15 | 12/15 | 11/15 |
| Repeat | Previous | 0.9437× | 0.8690× | 12/15 | 13/15 | 12/15 |
| Repeat | Current | 0.9153× | 0.8387× | 12/15 | 14/15 | 12/15 |

Only Jacobi 1D changed in the timed Objects and workers. The December 5 parity holdout measured 15/15 at both boundaries, with geometric means of 0.8116× and 0.8511× C. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| adi | 1.4122× | 1.3988× |
| jacobi-1d | 1.3646× | 0.8640× |
| gemver | 1.0350× | 0.6742× |
| fdtd-2d | 0.9765× | 0.9634× |
| jacobi-2d | 0.9661× | 0.8759× |
| ludcmp | 0.9493× | 0.9720× |
| floyd-warshall | 0.9482× | 0.9538× |
| syr2k | 0.9144× | 0.8049× |
| trmm | 0.8993× | 0.5724× |
| heat-3d | 0.8581× | 0.8553× |
| syrk | 0.8253× | 0.6093× |
| trisolv | 0.8174× | 0.9203× |
| symm | 0.8073× | 0.8626× |
| lu | 0.6816× | 0.6716× |
| gesummv | 0.5973× | 0.8752× |

All 30 programs passed strict C qualification and reproduced the previous output bits in original and decoded form. Linked tests cover owned input retention, occupied heap storage, changed geometry, aliases, signed zeros, nonfinite values and bounded allocation. The original and decoded source-work Objects are byte-identical to the previous compiler. [Output qualification](qualification.json) · [Linked edge checks](phase-edges.json) · [Source-work identity](source-work-object-identity.json)

Seven alternate vector shapes and schedules also use the checked inline reservation. Their linked original and decoded Objects match the previous compiler's output and heap receipts. The checks cover both vector orientations, odd and even lengths, different stage trip counts, overflow, nonfinite inputs and allocation denial. [Alternate vectors](alternate-vectors.json)
