# Align the packed middle of finite rectangular rows

For an admitted odd-width row the compiler can emit one scalar before its packed cells. It selects this order when the following paired stores fit the destination displacement and the two-element packs require fewer shifted source bases. The finite path retains the same cells, loads and arithmetic order within each cell. The checked path keeps its existing schedule.

| FDTD 2D reached second electric sweep | Previous | Current |
|---|---:|---:|
| Instructions per row | 84 | 83 |
| Adjusted-address additions per row | 2 | 1 |
| Input bytes per row | 696 | 696 |

The reached loop removes 400 address instructions over 400 rows. Its stack accesses stay at zero. The executed first electric and magnetic loops retain their instruction and byte counts. [Executed work](row-schedule-work.json)

## Eight fresh matched FDTD 2D comparisons

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval | Below C |
|---|---:|---:|---:|---:|---:|
| Complete call | 0.9925× | 0.9722× | +2.09% | +0.14% to +3.45% | 7/8 |
| Compiled entry | 0.9817× | 0.9646× | +1.77% | +0.13% to +3.29% | 7/8 |

The pooled ratios equally weight the ratios of medians. Both compiler arms and strict C were measured anew for each match. [Pooled timing](pooled-fdtd.json) · [Matched observations](scores.json)

## Full optimization-set comparisons

| Run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9782× | 0.9137× | 10/15 | 10/15 | 9/15 |
| First | Current | 0.9682× | 0.9207× | 11/15 | 11/15 | 11/15 |
| Repeat | Previous | 0.9557× | 0.8940× | 10/15 | 11/15 | 10/15 |
| Repeat | Current | 0.9739× | 0.9099× | 11/15 | 11/15 | 11/15 |

FDTD 2D is the sole changed Object and timing worker. The December 5 parity holdout measured 15/15 on each clock, with geometric means of 0.8116× and 0.8511× C. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.6475× | 1.4980× |
| adi | 1.3843× | 1.3987× |
| gemver | 1.3744× | 1.0609× |
| jacobi-2d | 1.1781× | 1.0138× |
| fdtd-2d | 0.9939× | 0.9633× |
| floyd-warshall | 0.9450× | 0.9538× |
| syr2k | 0.9269× | 0.8157× |
| ludcmp | 0.9036× | 0.9653× |
| heat-3d | 0.8784× | 0.8720× |
| syrk | 0.8550× | 0.6460× |
| trisolv | 0.8522× | 0.9571× |
| symm | 0.7737× | 0.8370× |
| trmm | 0.7345× | 0.5880× |
| lu | 0.6788× | 0.6749× |
| gesummv | 0.5835× | 0.8302× |

All 30 benchmark programs passed strict C and reproduced the previous output bits in original and decoded form. The FDTD linked checks cover exact outputs and bounded storage behavior, including skipped and repeated steps, varied geometry, signed zeros and nonfinite values. Four independently emitted stencil shapes match a scalar recurrence and exercise both schedules. [All benchmark outputs](qualification.json) · [FDTD phase checks](phase-edges.json) · [Alternate widths](alternate-rows.json)
