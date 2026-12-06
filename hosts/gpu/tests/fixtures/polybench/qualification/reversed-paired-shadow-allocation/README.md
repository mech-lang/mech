# Reserve two private phase banks together

Two automatic F64 banks now share the existing paired allocation with independent owner records. Logical allocation accounting and staged input copies stay in place. Bounded heaps resume the checked source path. On a declined reservation or a failed private phase, the source views stay available for replay.

| Program | Previous allocator calls | Current allocator calls | Previous allocated bytes | Current allocated bytes |
|---|---:|---:|---:|---:|
| jacobi-2d | 4 | 1 | 14,720 | 14,512 |
| heat-3d | 4 | 1 | 16,320 | 16,112 |

The linked allocation check also ran the previous Objects with paired runtime support. They still made four allocations. Heap and owner-storage size and alignment match across all three builds. The private banks' shared physical backing remains live until the last owner releases it. The emitted numerical phases are byte-identical before and after. [Allocator census](allocation-census.json) · [Numerical Object identity](numeric-phase-identity.json)

## Eight fresh matched comparisons

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval | Below C |
|---|---|---:|---:|---:|---:|---:|
| jacobi-2d | Complete call | 1.1249× | 1.0355× | +8.64% | +7.03% to +10.40% | 0/8 |
| jacobi-2d | Compiled entry | 1.0109× | 0.9697× | +4.25% | +2.63% to +5.50% | 8/8 |
| heat-3d | Complete call | 0.9219× | 0.8804× | +4.71% | +3.61% to +6.08% | 8/8 |
| heat-3d | Compiled entry | 0.8811× | 0.8490× | +3.78% | +2.54% to +4.86% | 8/8 |

Each comparison measures both Mech arms and strict C afresh. The pooled numbers equally weight the per-match ratios of medians. [Pooled estimates](pooled-timings.json) · [Matched observations](scores.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9775× | 0.9047× | 11/15 | 11/15 | 11/15 |
| First | Current | 0.9523× | 0.9140× | 11/15 | 11/15 | 10/15 |
| Repeat | Previous | 0.9594× | 0.8958× | 11/15 | 12/15 | 11/15 |
| Repeat | Current | 0.9663× | 0.9159× | 11/15 | 12/15 | 11/15 |

Jacobi 2D and Heat 3D are the only changed benchmark Objects and timing workers. The December 5 parity holdout measured 15/15 at both boundaries, with geometric means of 0.8116× and 0.8511× C. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.2740× | 1.4988× |
| adi | 1.4118× | 1.4184× |
| gemver | 1.2860× | 1.0835× |
| jacobi-2d | 1.0568× | 0.9728× |
| fdtd-2d | 0.9823× | 0.9616× |
| ludcmp | 0.9435× | 0.9753× |
| floyd-warshall | 0.9413× | 0.9424× |
| syr2k | 0.9335× | 0.8392× |
| heat-3d | 0.8823× | 0.8475× |
| syrk | 0.8584× | 0.6384× |
| symm | 0.8451× | 0.8925× |
| trisolv | 0.7919× | 0.9428× |
| trmm | 0.7560× | 0.7123× |
| lu | 0.6941× | 0.6747× |
| gesummv | 0.6327× | 0.7366× |

All 30 programs passed strict C qualification and reproduced the previous output bits in original and decoded form. Linked edge checks covered alternate geometry, seed aliases, nonfinite values, and bounded allocation. The compact runtime passed 35 tests with paired allocation enabled. [All benchmark outputs](qualification.json) · [Checked boundary cases](phase-edges.json) · [Runtime tests](runtime-tests.txt)
