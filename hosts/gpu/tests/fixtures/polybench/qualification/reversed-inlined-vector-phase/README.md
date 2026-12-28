# Inline small borrowed vector phases into terminal compact calls

Previous compiler `5befcea78a3f577305c62dbb3b61e5fc814c3824`. An admitted borrowed vector phase can run in the same frame as result reservation and publication when its legalized body fits the inline cost cap. The phase packet forwarding pass accepts only an address that stays private and exact word loads with unique dominating stores. The existing loop-edge proof can then thread the known state along the numerical backedge. The shadow geometry guard uses the checked span and exact dimension arithmetic from selected rows.

Jacobi 1D removes the separate numerical call and all seven input stores and reloads. The inlined kernel carries one loop edge around the repeated state dispatch. The admitted numerical entry and its former helper total 1,628 → 1,420 code bytes. The two simultaneously active native frames are replaced by a single frame, reducing their combined footprint from 368 to 304 bytes. [Machine work](jacobi-machine-work.json)

| Jacobi 1D | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.4307× | 1.2618× | +13.38% | +3.62% to +22.22% |
| Compiled entry | 0.9207× | 0.9040× | +1.84% | -6.37% to +11.57% |

Jacobi 1D uses four fresh matched sweeps. The other changed optimization programs use both full matched sweeps. Each estimate gives the matched sweeps equal weight and uses 24 balanced triples per sweep. [Pooled comparisons](pooled.json)

| Optimization set | Previous complete / C | Current complete / C | Previous entry / C | Current entry / C | Complete-call wins | Entry wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First full match | 0.8952× | 0.8889× | 0.8685× | 0.8508× | 12/15 | 13/15 |
| Second full match | 0.9096× | 0.8919× | 0.8274× | 0.8364× | 12/15 | 13/15 |

| Latest full match | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-1d | 1.3029× | 0.8192× |
| adi | 1.0489× | 1.0229× |
| gemver | 1.0112× | 0.7275× |
| jacobi-2d | 0.9999× | 0.9091× |
| fdtd-2d | 0.9939× | 0.9366× |
| floyd-warshall | 0.9429× | 0.9439× |
| ludcmp | 0.9151× | 1.0053× |
| heat-3d | 0.8868× | 0.8509× |
| syr2k | 0.8811× | 0.8213× |
| trmm | 0.8671× | 0.6184× |
| syrk | 0.8354× | 0.6602× |
| symm | 0.7917× | 0.9710× |
| trisolv | 0.7565× | 0.9218× |
| lu | 0.7011× | 0.6884× |
| gesummv | 0.6385× | 0.7922× |

All thirty programs pass strict C and match previous output bits in original and decoded form. Linked cases cover runtime selector changes, zero steps, aliasing, bounded denial, nonfinite values, signed zero, distinct stencil factors, and alternate row and column shapes. The staged result stays private until the original result handoff. [Qualification](qualification.json) · [Boundary checks](phase-edges.json) · [Independent stencils](alternate-vectors.json)

The parity holdout's frozen December 5 ratios remain the reporting reference at 15/15 below C on each clock. [Frozen result](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)
