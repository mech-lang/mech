# Matched optimization measurements

The sixteen-column tile reused the forward bank and reverse factors across twice as many columns. The emitted inner loop spilled vector values to the frame. The two confirmations found a BiCG slowdown at both boundaries. The accepted eight-column schedule stays in use.

Two independent confirmations used the same actors and fresh strict C samples. The compiler selection used the optimization set. Holdout observations for this experiment were zero.

| Boundary | Program | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Complete call | bicg | 1.097× | 1.400× | -21.64% | -25.91% to -17.66% |
| Complete call | mvt | 2.078× | 2.059× | +0.90% | -5.90% to +7.77% |
| Complete call | geomean | 1.510× | 1.698× | -11.08% | -14.92% to -7.22% |
| Compiled entry | bicg | 1.033× | 1.145× | -9.79% | -15.09% to -3.80% |
| Compiled entry | mvt | 1.294× | 1.386× | -6.62% | -15.29% to +0.48% |
| Compiled entry | geomean | 1.157× | 1.260× | -8.22% | -13.28% to -3.87% |

[First campaign](first/README.md) · [Independent repeat](confirmation/README.md)
