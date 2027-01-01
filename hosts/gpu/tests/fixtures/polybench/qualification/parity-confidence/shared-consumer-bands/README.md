# Share product coefficients across four rows

The exact compact product schedule can carry two private producer row pairs into its consumer. The compiler chooses an output tile from the admitted geometry and its accumulator and instruction budgets. Each loaded coefficient feeds both row pairs. Every accumulator consumes its factors in the previous order, and the epilogue keeps its source order.

For the measured input, the consumer issues 864 paired coefficient loads before the change and 432 afterward. Each load supplies four coefficients. It executes 9672 total tile instructions before the change and 9180 afterward. The producer retains its existing two-row reduction. The private band increases from 288 to 576 bytes. The consumer loop has no stack reads outside that bank and no stack stores. Its 3456 packed dot terms are unchanged.

All 30 original and decoded programs qualified. The exact-shape witnesses compared 2,608 calls across two independently selected geometries, including signed zeros, distinct NaN payloads, malformed shapes and allocation denial. The second geometry selects four columns per output tile. Only 2mm workers differ at either boundary.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.799× | 0.803× | 29/30 | 30/30 |
| Compiled entry | 0.824× | 0.830× | 29/30 | 28/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.791× | 0.924× | -14.43% | 0.879×–0.972× | -17.94% to -11.86% |
| Compiled entry | 0.966× | 1.163× | -16.95% | 1.112×–1.212× | -20.21% to -13.35% |

The accepted compiler keeps the prior two-row consumer.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/shared-consumer-bands --study shared-consumer-bands
```
