# Forward the next projection column's ordered square

Each admitted projection updates a private residual bank. All three trials use the first updated column to accumulate the next ordered sum of squares over its stored values. The original fold still handles the first pivot and checks the consumed result. A checked miss replays the original computation. The peeled schedule emits a separate first tile. The shared schedule uses one ordered projection body per tile width and selects the leading residual stores after computing the projection. The private-slot schedule carries two phase-local words across tile iterations.

All three schedules slowed the complete call. The shared projection path reduces the code-size increase and executes more stack transfers. The private two-word carry matched compiled-entry performance within measurement uncertainty. Complete calls still slowed. The accepted compiler was restored.

The strict C kernel processes two adjacent columns with its SIMD factors in registers. The full disassembly shows zero vector stack accesses. The selected Mech phase executes 525 vector stack transfers. The archived counts establish a difference in executed work. The experiments change code size and register placement together.

The peeled trial qualified all 30 programs in both artifact forms, and only Gram–Schmidt changed. The two follow-ups qualified the affected program. The exceptional and alternate-shape checks passed for all three schedules.

The matched comparator uses compiler source `a10f612a58c1499b80577d23b363fb0e91e7b06c`. Each trial has four independent 24-block comparisons at each boundary with fresh strict C measurements. All timing used the optimization set's Gram–Schmidt program. Original and decoded Objects agreed on their outputs and checked failures, including alternate shapes and partial traversals.

| Schedule | Scalar bank reads | Vector stack transfers | Phase code bytes | Frame bytes |
| --- | ---: | ---: | ---: | ---: |
| Selected | 1,800 | 525 | 4,864 | 720 |
| Peeled first tile | 1,220 | 612 | 8,828 | 752 |
| Shared projection | 1,220 | 837 | 7,488 | 752 |
| Shared projection with a private slot | 1,220 | 1,167 | 7,528 | 768 |

| Schedule | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Peeled first tile | Complete call | 1.325× | 1.456× | -8.96% | -11.26% to -5.92% |
| Peeled first tile | Compiled entry | 1.175× | 1.248× | -5.82% | -9.34% to -1.87% |
| Shared projection | Complete call | 1.295× | 1.389× | -6.78% | -10.33% to -3.05% |
| Shared projection | Compiled entry | 1.172× | 1.213× | -3.38% | -4.69% to -0.34% |
| Shared projection with a private slot | Complete call | 1.273× | 1.397× | -8.85% | -11.62% to -5.41% |
| Shared projection with a private slot | Compiled entry | 1.187× | 1.187× | 0.00% | -3.12% to +2.85% |

Run `python3 verify.py` to check the archived actors, timings and reached-code receipts.
