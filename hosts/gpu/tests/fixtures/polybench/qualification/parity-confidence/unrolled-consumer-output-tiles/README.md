# Unroll ordered reductions inside output tiles

The compact consumer keeps each independent ordered reduction in a bounded four- or eight-column output tile. The compiler chooses the width using the admitted extents and an estimate of the duplicated instruction count. Each tile advances through the complete reduction in source order and writes its two output rows before the next tile.

The measured geometry selects 8 columns. The previous reduction loop executed 136 backedge branches. The unrolled candidate executes 24 branches over output tiles and none over reduction terms. It rereads the packed factors for each tile. The producer uses the previous schedule, and the two reached loops fit within single executable pages on the compiled-entry workers.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.802× | 0.803× | 28/30 | 29/30 |
| Compiled entry | 0.826× | 0.827× | 29/30 | 29/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.868× | 0.804× | +7.97% | 0.765×–0.833× | +3.93% to +13.19% |
| Compiled entry | 1.036× | 0.978× | +5.95% | 0.949×–1.022× | +0.42% to +9.10% |

Compiler commit `cdca7efb1db1faf67a82bc18557a67bdf99f2db4` retains this schedule.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/unrolled-consumer-output-tiles --study unrolled-consumer-output-tiles
```
