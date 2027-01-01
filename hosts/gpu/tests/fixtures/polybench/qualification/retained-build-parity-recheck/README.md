# Fresh complete-call parity check

The previously published compiler is arm A at release `4fefa2effc`. It measured **10/15** complete calls below strict C. Arm B tested sharing loads in an ordered row square and measured **8/15**. Both compilers and strict C ran in the same balanced comparison.

Keep arm A for release. Cholesky measured **0.979×** with arm A and **1.000×** with arm B. The only changed executable at either timing boundary was Cholesky. BiCG measured **0.930×** on arm A and **1.034×** on arm B using identical executables.

The trial used the optimization set, with 24 balanced A/B/C triples per measured case and the existing complete-call and compiled-entry boundaries. Arm A is the same compiler in the preceding full holdout report. [Previous frozen holdout report](../complete-and-inner-shared-matvec-six-row-groups/README.md)

| Set and boundary | Retained Mech/C | Candidate Mech/C | Candidate speedup |
| --- | ---: | ---: | ---: |
| Optimization complete call | 1.082× | 1.083× | -0.13% |
| Optimization compiled entry | 1.123× | 1.116× | +0.62% |

## Individual optimization programs

| Program | Retained complete call | Candidate complete call | Candidate speedup | Retained compiled entry | Candidate compiled entry | Candidate speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| gramschmidt | 1.970× | 1.994× | -1.20% | 1.623× | 1.629× | -0.38% |
| mvt | 1.925× | 1.722× | +11.79% | 1.328× | 1.241× | +6.97% |
| 3mm | 1.658× | 1.671× | -0.73% | 1.828× | 1.793× | +1.94% |
| 2mm | 1.334× | 1.370× | -2.68% | 2.237× | 2.212× | +1.15% |
| durbin | 1.246× | 1.123× | +10.95% | 1.339× | 1.290× | +3.75% |
| seidel-2d | 0.983× | 0.981× | +0.18% | 0.989× | 0.988× | +0.12% |
| cholesky | 0.979× | 1.000× | -2.06% | 0.911× | 0.908× | +0.36% |
| deriche | 0.979× | 0.988× | -0.87% | 0.979× | 0.985× | -0.67% |
| correlation | 0.975× | 0.970× | +0.43% | 0.960× | 0.975× | -1.52% |
| bicg | 0.930× | 1.034× | -10.06% | 0.917× | 0.986× | -7.03% |
| atax | 0.911× | 0.924× | -1.38% | 0.984× | 1.017× | -3.25% |
| nussinov | 0.901× | 0.889× | +1.38% | 0.857× | 0.836× | +2.58% |
| gemm | 0.799× | 0.849× | -5.89% | 0.995× | 0.956× | +4.14% |
| covariance | 0.751× | 0.732× | +2.59% | 1.024× | 1.014× | +0.93% |
| doitgen | 0.738× | 0.756× | -2.36% | 0.726× | 0.719× | +0.91% |

The focused Cholesky comparisons and reached single-stream work are preserved in the qualification receipts. Run `python3 verify.py` to verify both arms, strict C workers, outputs, statistics and parity counts.
