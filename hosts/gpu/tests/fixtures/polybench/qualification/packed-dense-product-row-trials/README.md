# Packed left rows in ordered dense products

The packed band stores adjacent input rows in each SIMD register. Each output keeps the same source-ordered additions and the original multiplication operands. One packed band is shared by several adjacent output tiles, and the temporary remains private to the compiled call. The Mech programs and strict C controls were identical across trials.

| 3mm variant | Complete-call Mech/C | Compiled-entry Mech/C |
| --- | ---: | ---: |
| Packed four-column tile | 1.012× → 0.983× | 1.697× → 1.665× |
| Merge the final two columns | 1.035× → 0.962× | 1.728× → 2.674× |
| Merged tile with the primary entry first | 0.971× → 0.945× | 1.711× → 2.021× |
| Separate packed two-column tail | 1.048× → 1.294× | 1.690× → 1.643× |
| Merged tile with existing stack space | 1.026× → 1.201× | 1.744× → 1.672× |

The existing published compiler remains selected.

The wider merged fringe reduced the reached inner tile bodies from 50,280 instructions to 30,072 and removed the 4,640 broadcast instructions from those bodies. The count is derived from the exact Object disassembly and admitted geometry. Packing and final lane rearrangement execute outside those bodies.

The merged fringe showed a complete-call gain and an ordinary compiled-entry regression at the standard linked placement. Under matched function placement, both fresh compiled-entry comparisons improved. The separate direct-output control and the warm sampled arithmetic also improved. The existing export-order option and a primary-entry-first Object still produced an ordinary-entry regression. These experiments establish linked-layout sensitivity, with the specific hardware cause unresolved.

The final variant reserves its packed band only in the proved unused portion of the existing admitted stack tier. Edge checks cover both sides of its capacity threshold. Original and decoded calls preserve bitwise outputs and statuses, including exceptional values and allocation limits. The scoped 2mm Objects and both executable boundaries match the prior build.

Run `python3 verify.py` to reconstruct all archived optimization-only samples, ratios and intervals.
