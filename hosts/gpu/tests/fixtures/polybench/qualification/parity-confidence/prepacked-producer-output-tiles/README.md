# Pack row factors once for provable producer tiles

An exact producer can reuse two privately packed coefficient rows for every output tile. Packing happens inside the generated entry after input admission. The two products preserve each accumulator's order and each epilogue's rounding.

The measured producer uses 6-column tiles. Its 168 reduction-loop branch executions become 24 branches over output tiles. Both reached loops fit within individual executable pages. Relative to the earlier unrolled producer, every tile removes 22 loads and 22 lane joins. Each pair of input rows adds one 55-instruction packing pass. Across 24 tiles and eight row pairs, this removes 616 factor instructions and uses 352 bytes of private stack.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.804× | 0.804× | 27/30 | 28/30 |
| Compiled entry | 0.819× | 0.820× | 29/30 | 29/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.810× | 0.831× | -2.55% | 0.799×–0.862× | -6.19% to +1.96% |
| Compiled entry | 0.978× | 1.044× | -6.31% | 0.999×–1.091× | -9.84% to -2.01% |

The accepted compiler keeps the prior ordered loop.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/prepacked-producer-output-tiles --study prepacked-producer-output-tiles
```
