# Share the ordered prefix across adjacent triangular columns

The compiler proves that the state advances the column within the same private row and that the next update only reads earlier solved cells. A SIMD tile shares the current row prefix across neighboring outputs. The generated corrections append any dependence on the earlier results in source order before dividing by the corresponding diagonal. A failed checked group leaves its first cell to the ordinary source path.

The admitted rows use 171 four-column tiles and 19 two-column tiles. Their shared prefixes and scalar corrections retain the same 9,880 lower products. Loads of the product inputs fall from 19,760 to 6,347 instructions. The ordinary emitter covers the remaining single columns and declined geometry. [Work census](executed-work.json) · [LU machine code](lu-factorization.s.txt) · [LUDCMP machine code](ludcmp-factorization.s.txt)

| Program | Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| LU | Focused | Complete call | 1.020× | 0.712× | +43.34% |
| LU | Focused | Compiled entry | 1.000× | 0.710× | +40.75% |
| LU | Confirmation | Complete call | 1.013× | 0.744× | +36.07% |
| LU | Confirmation | Compiled entry | 0.960× | 0.675× | +42.12% |
| LU | First full run | Complete call | 1.011× | 0.732× | +38.21% |
| LU | First full run | Compiled entry | 0.987× | 0.711× | +38.84% |
| LU | Full repeat | Complete call | 1.020× | 0.729× | +40.00% |
| LU | Full repeat | Compiled entry | 0.964× | 0.682× | +41.34% |
| LUDCMP | Focused | Complete call | 1.172× | 0.922× | +27.11% |
| LUDCMP | Focused | Compiled entry | 1.299× | 1.002× | +29.70% |
| LUDCMP | Confirmation | Complete call | 1.202× | 0.942× | +27.62% |
| LUDCMP | Confirmation | Compiled entry | 1.284× | 1.030× | +24.66% |
| LUDCMP | First full run | Complete call | 1.174× | 0.935× | +25.62% |
| LUDCMP | First full run | Compiled entry | 1.320× | 1.025× | +28.77% |
| LUDCMP | Full repeat | Complete call | 1.185× | 0.930× | +27.43% |
| LUDCMP | Full repeat | Compiled entry | 1.314× | 1.020× | +28.90% |
| Optimization geometric mean | First full run | Complete call | 1.098× | 1.064× | +3.21% |
| Optimization geometric mean | First full run | Compiled entry | 1.051× | 1.001× | +4.96% |
| Optimization geometric mean | Full repeat | Complete call | 1.095× | 1.034× | +5.95% |
| Optimization geometric mean | Full repeat | Compiled entry | 1.041× | 0.998× | +4.32% |

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full run | 10/15 | 8/15 | 8/15 |
| Optimization, full repeat | 10/15 | 8/15 | 8/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

Only LU and LUDCMP changed Objects. All 30 programs passed strict C qualification and matched the previous output bits in original and decoded form. The linked checks cover 46 inputs per form across four heap modes. The default heap still reports one 12,800-byte allocation for LU and three allocations totaling 13,440 bytes for LUDCMP. [Matched measurements](scores.json) · [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
