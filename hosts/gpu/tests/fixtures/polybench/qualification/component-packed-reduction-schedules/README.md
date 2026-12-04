# Packed product reduction schedules

The trials use the unchanged 2mm benchmark and the selected compiler from 9061bb3e1b. Each row pools four independent 24-block comparisons, with a fresh strict C measurement in every block. Complete calls include setup and cleanup. Compiled entry uses the prepared input boundary. The artifacts check source and decoded forms, signed zeros, distinct NaN payloads, geometry errors and bounded allocation failures.

| Trial | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Eight-row bands | Complete call | 1.187× | 1.302× | -8.85% | -12.48% to -4.39% |
| Eight-row bands | Compiled entry | 1.963× | 2.077× | -5.51% | -8.09% to -1.29% |
| Paired reduction terms | Complete call | 1.219× | 1.264× | -3.53% | -11.35% to +4.12% |
| Paired reduction terms | Compiled entry | 2.003× | 2.033× | -1.48% | -4.65% to +1.95% |

Both products use two eight-row bands. The coefficient loads in their inner loops fall from 1,656 to 828. The producer uses a separate two-column fringe, which adds 176 packed-left loads. The reached bank vector reads fall from 3,592 to 2,940, while both versions execute 512 bank vector stores, 6,816 vector adds and 6,960 vector multiplies. Two extra stack scalar reads and writes run. The arithmetic body grows from 3,916 to 6,308 bytes. The focused confirmations show a loss at both timing boundaries, so the four-row schedule remains selected.

The two packed products advance the reduction cursor once per pair of terms. Each output retains its original positive-zero seed, source operand order and sequence of independently rounded additions. A single residual term covers odd extents. The exact countdown count falls from 784 to 392 in each artifact form. The candidate leaves bank traffic and floating-point counts equal while growing arithmetic from 3,916 to 4,980 bytes. Both paired confidence intervals span zero. The selected compiler retains the earlier schedule.

The archived confirmation verifiers recompute the scores from the exact timing actors and process outputs.
