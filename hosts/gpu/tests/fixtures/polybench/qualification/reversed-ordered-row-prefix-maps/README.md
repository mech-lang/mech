# Evaluate adjacent outputs of proved row prefix reductions

The private matrix map updates one row from its pivot through its last column. The ordered reductions read earlier columns of that row and earlier rows of the same bank. Those input cells remain untouched throughout the update. The compiler derives this geometry and the exact subtraction from source, then uses the shared AArch64 product tile. Each output keeps its separate positive-zero accumulator, term order and rounded multiply and add. A nonfinite difference abandons the private computation and retains checked source replay.

The full-width loop loads one coefficient and four adjacent inputs, then advances both input addresses once for four independent outputs. The source visits 10,660 upper-row product terms in each factorization. Across the full-width and remainder loops, product input load instructions fall from 21,320 to 6,320. Direct stores remove the separate map scratch and publication pass. The shared factorization symbol shrinks from 3,608 to 1,864 bytes and its frame from 14,960 to 768 bytes. [Work census](executed-work.json) · [LU machine code](lu-factorization.s.txt) · [LUDCMP machine code](ludcmp-factorization.s.txt)

| Program | Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| LU | Focused | Complete call | 1.804× | 1.104× | +63.43% |
| LU | Focused | Compiled entry | 1.877× | 1.119× | +67.82% |
| LU | Confirmation | Complete call | 1.864× | 1.114× | +67.32% |
| LU | Confirmation | Compiled entry | 1.834× | 1.085× | +69.00% |
| LU | First full run | Complete call | 1.843× | 1.109× | +66.17% |
| LU | First full run | Compiled entry | 1.777× | 1.072× | +65.69% |
| LU | Full repeat | Complete call | 1.753× | 1.059× | +65.48% |
| LU | Full repeat | Compiled entry | 1.822× | 1.105× | +64.93% |
| LUDCMP | Focused | Complete call | 1.828× | 1.253× | +45.89% |
| LUDCMP | Focused | Compiled entry | 2.090× | 1.413× | +47.95% |
| LUDCMP | Confirmation | Complete call | 1.880× | 1.286× | +46.19% |
| LUDCMP | Confirmation | Compiled entry | 2.090× | 1.374× | +52.08% |
| LUDCMP | First full run | Complete call | 1.827× | 1.243× | +47.05% |
| LUDCMP | First full run | Compiled entry | 2.123× | 1.405× | +51.06% |
| LUDCMP | Full repeat | Complete call | 1.878× | 1.294× | +45.15% |
| LUDCMP | Full repeat | Compiled entry | 2.128× | 1.436× | +48.22% |
| Optimization geometric mean | First full run | Complete call | 1.166× | 1.120× | +4.05% |
| Optimization geometric mean | First full run | Compiled entry | 1.104× | 1.048× | +5.36% |
| Optimization geometric mean | Full repeat | Complete call | 1.132× | 1.094× | +3.43% |
| Optimization geometric mean | Full repeat | Compiled entry | 1.123× | 1.051× | +6.90% |

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full run | 8/15 | 7/15 | 7/15 |
| Optimization, full repeat | 8/15 | 7/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

Only LU and LUDCMP changed Objects. Both forms of all 30 programs matched strict C qualification and the previous output bits. The two linked Objects and their decoded forms matched the previous compiler across 42 inputs and four heap modes. Recorded heap requests stayed at one allocation and 12,800 bytes for LU and three allocations and 13,440 bytes for LUDCMP. The two full runs independently improved both optimization geometric means. [Matched observations](scores.json) · [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
