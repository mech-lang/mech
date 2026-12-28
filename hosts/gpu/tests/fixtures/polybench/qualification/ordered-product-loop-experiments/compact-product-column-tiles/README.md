# Matched optimization measurements

The four-column product tile shared the left loads across two right vector packs. The emitted 2mm loop used four plain scalar loads and four separate broadcasts where the older two-column tile used broadcast loads. The two confirmations found a complete-call slowdown in 2mm and no repeatable entry gain. The accepted dense product schedule stays in use.

Two independent confirmations used the same actors and fresh strict C samples. The compiler selection used the optimization set. Holdout observations for this experiment were zero.

| Boundary | Program | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Complete call | 2mm | 1.292× | 1.664× | -22.38% | -25.27% to -16.69% |
| Complete call | 3mm | 2.128× | 1.537× | +38.40% | -9.05% to +54.99% |
| Complete call | geomean | 1.658× | 1.600× | +3.65% | -15.38% to +11.06% |
| Compiled entry | 2mm | 2.282× | 2.300× | -0.78% | -6.41% to +5.81% |
| Compiled entry | 3mm | 1.858× | 1.954× | -4.90% | -18.21% to +3.82% |
| Compiled entry | geomean | 2.060× | 2.120× | -2.87% | -10.43% to +2.75% |

[First campaign](first/README.md) · [Independent repeat](confirmation/README.md)
