# Complete-call and compiled-entry PolyBench timings

The optimization set selected initialization of private projection banks through their first writes. The fixed holdout ran after PR #1001 commit `64d03c2d55` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed compiled programs are gramschmidt. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The full Gram–Schmidt traversal copies 7,360 bytes, down from 16,800 bytes. The original and decoded Objects preserve arithmetic, result layouts and source replay. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `a1b758e4c5680d5d1ed3053a81ec5dc5863b4a34`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.981× | 0.987× | -0.59% | -2.83% to +1.40% |
| Optimization | Compiled entry | 15/15 | 1.023× | 1.007× | +1.60% | -0.25% to +2.94% |
| Holdout | Complete call | 15/15 | 5.480× | 5.485× | -0.08% | -1.31% to +0.70% |
| Holdout | Compiled entry | 15/15 | 5.448× | 5.529× | -1.47% | -2.58% to -0.08% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.993×), deriche (0.984×), cholesky (0.983×), correlation (0.954×), atax (0.923×), nussinov (0.872×), doitgen (0.865×), gemm (0.856×), bicg (0.782×), covariance (0.648×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 9/15 | seidel-2d (0.988×), deriche (0.980×), gemm (0.975×), correlation (0.907×), covariance (0.890×), cholesky (0.882×), nussinov (0.858×), doitgen (0.722×), bicg (0.658×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| mvt | 1.358× | 1.394× | -2.58% | 1.178× | 1.107× | +6.47% |
| gramschmidt | 1.464× | 1.351× | +8.36% | 1.422× | 1.301× | +9.26% |
| 2mm | 1.474× | 1.259× | +17.07% | 1.627× | 1.675× | -2.88% |
| durbin | 1.200× | 1.213× | -1.08% | 1.334× | 1.266× | +5.31% |
| 3mm | 1.073× | 1.024× | +4.77% | 1.225× | 1.275× | -3.92% |
| seidel-2d | 0.994× | 0.993× | +0.10% | 0.991× | 0.988× | +0.30% |
| deriche | 0.989× | 0.984× | +0.43% | 0.984× | 0.980× | +0.37% |
| cholesky | 0.977× | 0.983× | -0.68% | 0.873× | 0.882× | -1.06% |
| correlation | 0.870× | 0.954× | -8.78% | 0.907× | 0.907× | +0.00% |
| atax | 0.872× | 0.923× | -5.53% | 1.000× | 1.034× | -3.27% |
| nussinov | 0.884× | 0.872× | +1.35% | 0.844× | 0.858× | -1.62% |
| doitgen | 0.773× | 0.865× | -10.64% | 0.764× | 0.722× | +5.82% |
| gemm | 0.822× | 0.856× | -4.05% | 1.015× | 0.975× | +4.10% |
| bicg | 0.736× | 0.782× | -5.86% | 0.699× | 0.658× | +6.25% |
| covariance | 0.657× | 0.648× | +1.47% | 0.890× | 0.890× | +0.00% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.801× | 22.766× | +0.15% | 23.434× | 23.586× | -0.65% |
| ludcmp | 20.565× | 20.563× | +0.01% | 22.644× | 22.635× | +0.04% |
| adi | 20.159× | 20.131× | +0.14% | 20.448× | 20.489× | -0.20% |
| jacobi-2d | 15.711× | 15.731× | -0.13% | 14.210× | 14.475× | -1.83% |
| jacobi-1d | 10.824× | 10.689× | +1.27% | 10.297× | 10.698× | -3.75% |
| heat-3d | 10.063× | 9.922× | +1.42% | 9.895× | 9.913× | -0.18% |
| floyd-warshall | 8.667× | 8.666× | +0.01% | 7.686× | 7.615× | +0.93% |
| fdtd-2d | 7.286× | 7.184× | +1.41% | 7.371× | 7.353× | +0.24% |
| gemver | 3.722× | 3.903× | -4.64% | 3.344× | 3.244× | +3.07% |
| trmm | 1.939× | 1.985× | -2.29% | 1.593× | 1.613× | -1.21% |
| gesummv | 1.933× | 1.960× | -1.36% | 2.339× | 2.439× | -4.09% |
| symm | 1.862× | 1.934× | -3.72% | 1.827× | 1.845× | -0.93% |
| syr2k | 1.787× | 1.781× | +0.35% | 1.714× | 1.762× | -2.70% |
| trisolv | 1.586× | 1.614× | -1.76% | 2.019× | 2.198× | -8.14% |
| syrk | 1.606× | 1.480× | +8.51% | 1.574× | 1.609× | -2.17% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.494× | 1.530× | -2.38% |
| 3mm | 1.154× | 1.179× | -2.07% |
| atax | 0.853× | 0.820× | +4.08% |
| gemm | 0.643× | 0.683× | -5.81% |
| doitgen | 0.692× | 0.671× | +3.06% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.820×), gemm (0.683×), doitgen (0.671×) |
| Holdout | 0/15 | — | — | No direct measurement |
