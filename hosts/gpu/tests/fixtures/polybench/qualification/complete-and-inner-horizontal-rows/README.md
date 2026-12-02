# Complete-call and compiled-entry timings after horizontal row lowering

The optimization set selected horizontal row lowering for Seidel-2D. The final compiler keeps the previously accepted Gram–Schmidt implementation. The carried range certificate was excluded after its compiled-entry confirmation regressed. The independent holdout ran after PR #1001 commit `37d9d20f19` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `207f3345267c09d78208ef3cadcc0a22ba5aa996`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.696× | 1.598× | +6.14% | +2.96% to +8.70% |
| Optimization | Compiled entry | 15/15 | 1.796× | 1.684× | +6.65% | +4.51% to +8.50% |
| Holdout | Complete call | 15/15 | 6.514× | 6.608× | -1.43% | -2.59% to -0.10% |
| Holdout | Compiled entry | 15/15 | 6.619× | 6.631× | -0.19% | -1.37% to +1.24% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 3/15 | 3/15 | doitgen (0.816×), gemm (0.809×), covariance (0.767×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 2/15 | 2/15 | gemm (0.991×), doitgen (0.727×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.062× | 4.233× | -4.03% | 4.329× | 4.358× | -0.67% |
| deriche | 2.887× | 2.882× | +0.17% | 2.878× | 2.869× | +0.32% |
| mvt | 2.640× | 2.689× | -1.86% | 2.032× | 1.903× | +6.77% |
| correlation | 2.383× | 2.457× | -2.99% | 2.876× | 2.814× | +2.21% |
| 3mm | 2.345× | 2.000× | +17.26% | 1.893× | 1.926× | -1.70% |
| nussinov | 1.765× | 1.730× | +1.99% | 1.753× | 1.716× | +2.20% |
| cholesky | 1.562× | 1.584× | -1.44% | 1.414× | 1.414× | +0.00% |
| durbin | 1.549× | 1.575× | -1.62% | 1.762× | 1.746× | +0.92% |
| bicg | 1.572× | 1.494× | +5.23% | 1.415× | 1.441× | -1.82% |
| atax | 1.383× | 1.477× | -6.33% | 1.730× | 1.826× | -5.24% |
| 2mm | 1.389× | 1.416× | -1.88% | 2.163× | 2.198× | -1.59% |
| seidel-2d | 2.419× | 1.032× | +134.44% | 2.416× | 1.028× | +135.05% |
| doitgen | 0.793× | 0.816× | -2.82% | 0.787× | 0.727× | +8.26% |
| gemm | 0.832× | 0.809× | +2.94% | 0.957× | 0.991× | -3.37% |
| covariance | 0.779× | 0.767× | +1.55% | 1.120× | 1.058× | +5.88% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| jacobi-2d | 28.656× | 28.653× | +0.01% | 27.497× | 27.342× | +0.57% |
| lu | 27.862× | 27.823× | +0.14% | 28.729× | 28.874× | -0.50% |
| ludcmp | 23.400× | 23.724× | -1.36% | 27.328× | 27.457× | -0.47% |
| adi | 20.321× | 20.459× | -0.67% | 20.520× | 20.284× | +1.16% |
| heat-3d | 10.340× | 10.558× | -2.06% | 10.217× | 10.336× | -1.15% |
| jacobi-1d | 9.826× | 10.052× | -2.25% | 9.987× | 10.086× | -0.97% |
| floyd-warshall | 7.680× | 7.609× | +0.93% | 8.130× | 8.058× | +0.90% |
| fdtd-2d | 7.478× | 7.481× | -0.04% | 7.315× | 7.291× | +0.33% |
| gemver | 3.827× | 4.000× | -4.31% | 3.465× | 3.498× | -0.96% |
| trmm | 3.267× | 3.343× | -2.29% | 2.650× | 2.586× | +2.46% |
| symm | 2.934× | 2.994× | -2.01% | 2.668× | 2.794× | -4.50% |
| syrk | 2.549× | 2.638× | -3.39% | 2.396× | 2.342× | +2.30% |
| syr2k | 2.494× | 2.466× | +1.14% | 2.353× | 2.434× | -3.33% |
| gesummv | 1.918× | 1.865× | +2.85% | 2.372× | 2.451× | -3.19% |
| trisolv | 1.628× | 1.762× | -7.63% | 2.327× | 2.218× | +4.92% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.489× | 1.477× | +0.79% |
| 3mm | 1.376× | 1.320× | +4.23% |
| gemm | 0.657× | 0.643× | +2.21% |
| doitgen | 0.649× | 0.643× | +0.97% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.643×), doitgen (0.643×) |
| Holdout | 0/15 | — | — | No direct measurement |
