# Load adjacent exact epilogue leaves together

The unrolled consumer proves each matrix epilogue leaf has the exact output shape. Rebase its address once per adjacent output tile and use fixed within-tile displacements to load and store adjacent packs. The original ordered reductions and scalar expression tree are preserved.

For 2mm, each tile uses four paired loads for the final epilogue in place of eight independent vector loads. The product loop executes 21 fewer instructions per tile and 504 fewer instructions per call. At both boundaries, the continuing producer loop and the consumer arithmetic counts agree. Both reached loops fit within individual executable pages.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.800× | 0.801× | 30/30 | 30/30 |
| Compiled entry | 0.819× | 0.820× | 29/30 | 28/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.788× | 0.790× | -0.20% | 0.748×–0.818× | -3.05% to +4.33% |
| Compiled entry | 0.975× | 0.998× | -2.28% | 0.957×–1.042× | -6.35% to +2.32% |

The accepted compiler keeps the prior epilogue loads.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/paired-consumer-epilogue --study paired-consumer-epilogue
```
