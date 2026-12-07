# Paired terms in the packed product consumer

The compact producer already stores consecutive terms in a private interleaved bank. An admitted even consumer reduction can fetch two consecutive factors in one paired SIMD load. Each accumulator consumes the factors in their original order.

In the compiled 2mm worker, the consumer runs 72 reduction-loop branches per call, down from 136. Two continuing terms execute 114 instructions, down from 118. Both reached arithmetic loops fit within single executable pages. The producer still performs its original one-term traversal.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.794× | 0.799× | 30/30 | 28/30 |
| Compiled entry | 0.830× | 0.828× | 28/30 | 28/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.826× | 0.808× | +2.19% | 0.771×–0.846× | -1.33% to +6.08% |
| Compiled entry | 0.994× | 0.994× | +0.04% | 0.950×–1.036× | -4.31% to +4.29% |

The accepted compiler keeps the prior ordered loop.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/paired-packed-consumer-terms --study paired-packed-consumer-terms
```
