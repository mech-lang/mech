# Store replayable selected rows directly

The compiler can write a selected row into its exclusively owned result bank when each active cell reads other rows of that bank. Identity cells keep their exact bits. The entry checks the reached geometry and requires other views to be disjoint. A nonfinite result can replay the selected computation because its inputs remain available in untouched cells. The existing checked map serves other layouts and bounded allocation.

Four reached ADI sites used to write one finished row to scratch and copy it back on every visit. The new path stores directly on all 1,440 recorded row updates. Both Objects make 141 logical allocation requests.

| Work per ADI call | Previous | Current |
|---|---:|---:|
| Selected-row bytes copied | 230,400 | 0 |
| Total explicit compact copy bytes | 358,400 | 128,000 |
| Materialized cells at the four row sites | 28,800 | 28,800 |
| Entry code bytes | 101,020 | 99,860 |
| Entry stack bytes | 14,448 | 14,432 |

The source-work diagnostic measures the same four source sites in both compilers. [Copy census](copy-work.json) · [Entry sizes](entry-sizes.json)

## Fresh matched ADI comparisons

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.3789× | 1.2858× | +7.24% | +6.09% to +8.72% |
| Compiled entry | 1.3867× | 1.2801× | +8.33% | +7.03% to +10.04% |

Each of the four matches times both compilers and strict C afresh. Pooled results give equal weight to the ratios of medians from those matches. [Pooled timings](pooled-adi.json) · [Matched results](scores.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9164× | 0.8655× | 11/15 | 14/15 | 11/15 |
| First | Current | 0.9202× | 0.8653× | 12/15 | 13/15 | 12/15 |
| Repeat | Previous | 0.9120× | 0.8718× | 11/15 | 14/15 | 11/15 |
| Repeat | Current | 0.9214× | 0.8593× | 11/15 | 13/15 | 11/15 |

ADI is the sole changed Object and timing worker. The December 5 frozen parity holdout measured 15/15 on both clocks. [Frozen holdout](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 1.6797× | 1.0006× |
| adi | 1.2710× | 1.2866× |
| gemver | 1.0799× | 0.7474× |
| fdtd-2d | 1.0059× | 0.9848× |
| jacobi-2d | 0.9617× | 0.8822× |
| floyd-warshall | 0.9436× | 0.9490× |
| symm | 0.9408× | 0.8907× |
| ludcmp | 0.9206× | 0.9842× |
| syr2k | 0.9048× | 0.8392× |
| heat-3d | 0.8595× | 0.8236× |
| syrk | 0.8471× | 0.7248× |
| trmm | 0.7479× | 0.5854× |
| trisolv | 0.7434× | 0.9000× |
| lu | 0.6867× | 0.7008× |
| gesummv | 0.6391× | 0.8003× |

All 30 programs pass strict-C qualification and reproduce the previous Mech bits in original and decoded form. Linked checks cover nonfinite replay, row bounds, aliases, signed zeros and bounded allocation. The independent row cases exercise two geometries and a same-row dependency that keeps its original Object. [Qualification](qualification.json) · [Linked checks](phase-edges.json) · [Independent row witnesses](independent-rows.json)
