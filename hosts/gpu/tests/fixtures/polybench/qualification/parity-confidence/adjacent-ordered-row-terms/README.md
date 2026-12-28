# Adjacent terms in ordered row pairs

The exact row-lane producer can issue one contiguous SIMD load per row when the admitted term count is positive and even. Lane exchanges supply the two consecutive original terms in order. The compiler selects the schedule from the proved row extents and a representable load displacement.

On 2mm, the producer's reduction-loop branches fall from 168 to 88 per call. Each pair of continuing terms now uses 91 instructions instead of 96. The producer and consumer loop bodies stay within single executable pages on the compiled-entry workers. Both arithmetic stages preserve each accumulator's original sequence of products, additions, and epilogue operations.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.796× | 0.796× | 30/30 | 30/30 |
| Compiled entry | 0.828× | 0.825× | 28/30 | 29/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.816× | 0.819× | -0.34% | 0.793×–0.857× | -4.63% to +3.57% |
| Compiled entry | 1.031× | 1.049× | -1.75% | 1.000×–1.084× | -5.33% to +2.65% |

The accepted compiler keeps the prior ordered loop.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/adjacent-ordered-row-terms --study adjacent-ordered-row-terms
```
