# Independent loads for strided F64 lanes

The AArch64 lowering loads the two source F64 cells into separate registers, then joins their low lanes. Both memory reads can issue independently. The lowering keeps their address and load order and preserves both bit patterns. The producer's arithmetic and loop order are unchanged.

On the measured product the candidate replaces 176 dependent lane fills with independent scalar loads. Both reached loops fit within one executable page each in the compiled-entry worker. The consumer uses the accepted unrolled output tiles.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.800× | 0.797× | 29/30 | 30/30 |
| Compiled entry | 0.830× | 0.826× | 27/30 | 29/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.822× | 0.798× | +2.97% | 0.762×–0.836× | -0.84% to +6.28% |
| Compiled entry | 0.967× | 0.978× | -1.07% | 0.939×–1.020× | -5.42% to +2.94% |

The accepted compiler keeps the prior ordered loop.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/independent-strided-f64-loads --study independent-strided-f64-loads
```
