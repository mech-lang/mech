# Extend bounded unrolling to product producers

An exact producer can use the same bounded output tiling as the consumer. Independent scalar loads use the admitted fixed row offsets directly. It reads the original two source rows and leaves completed values in the existing private interleaved bank. The two products preserve each accumulator's order and each epilogue's rounding.

The measured producer uses 6-column tiles. Its 168 reduction-loop branch executions become 24 branches over output tiles. It rereads row factors for each tile. The compiler aligns this short AArch64 Object body to a 4 KiB boundary. Both reached loops fit within individual executable pages. Fixed-offset loads reduce address additions from 70 to 28 per tile compared with the untimed first unrolled layout.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.802× | 0.801× | 29/30 | 30/30 |
| Compiled entry | 0.825× | 0.825× | 29/30 | 29/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.821× | 0.860× | -4.59% | 0.815×–0.889× | -7.81% to -0.48% |
| Compiled entry | 0.975× | 1.050× | -7.08% | 1.001×–1.090× | -10.31% to -3.08% |

The accepted compiler keeps the prior ordered loop.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/unrolled-producer-output-tiles --study unrolled-producer-output-tiles
```
