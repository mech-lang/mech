# Matched optimization measurements

Carrying both row bases removed 252 reached integer additions for BiCG and 300 for MVT. The counted paired loops kept the same matrix and factor loads and had zero stack accesses. The confirmation intervals provide no repeatable complete-call speedup. The paired compiled-entry aggregate slowed by 4.20%. The accepted row address schedule stays in use.

Two independent confirmations used the same actors and fresh strict C samples. The compiler selection used the optimization set. Holdout observations for this experiment were zero.

| Boundary | Program | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Complete call | bicg | 1.044× | 1.067× | -2.14% | -8.92% to +4.75% |
| Complete call | mvt | 1.991× | 1.958× | +1.69% | -2.05% to +6.98% |
| Complete call | geomean | 1.442× | 1.445× | -0.24% | -3.96% to +4.28% |
| Compiled entry | bicg | 1.061× | 1.116× | -4.92% | -9.00% to +0.06% |
| Compiled entry | mvt | 1.243× | 1.288× | -3.47% | -9.91% to +2.45% |
| Compiled entry | geomean | 1.149× | 1.199× | -4.20% | -7.98% to -0.42% |

[First campaign](first/README.md) · [Independent repeat](confirmation/README.md)
