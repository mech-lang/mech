# Complete-call and compiled-entry PolyBench timings

The optimization set selected eliminating proved dead literal seeds from fixed private recurrences. The independent holdout ran after PR #1001 commit `d953edbed9` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were deriche. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `db4f1409df6764c6f19fa83a44c90b174f5cb192`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.283× | 1.221× | +5.11% | +2.48% to +9.10% |
| Optimization | Compiled entry | 15/15 | 1.304× | 1.248× | +4.44% | +2.56% to +6.21% |
| Holdout | Complete call | 15/15 | 5.495× | 5.419× | +1.39% | -0.59% to +2.28% |
| Holdout | Compiled entry | 15/15 | 5.410× | 5.419× | -0.17% | -1.47% to +1.14% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 5/15 | 6/15 | deriche (0.999×), seidel-2d (0.992×), nussinov (0.923×), gemm (0.855×), doitgen (0.781×), covariance (0.746×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 5/15 | 5/15 | seidel-2d (0.989×), deriche (0.983×), gemm (0.971×), nussinov (0.848×), doitgen (0.722×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.389× | 3.251× | +4.23% | 3.144× | 3.054× | +2.96% |
| 3mm | 2.438× | 2.303× | +5.89% | 1.791× | 1.742× | +2.78% |
| mvt | 2.091× | 1.964× | +6.49% | 1.508× | 1.360× | +10.87% |
| cholesky | 1.518× | 1.525× | -0.43% | 1.375× | 1.360× | +1.16% |
| 2mm | 1.349× | 1.340× | +0.68% | 2.289× | 2.349× | -2.57% |
| durbin | 1.238× | 1.224× | +1.14% | 1.258× | 1.226× | +2.62% |
| correlation | 1.147× | 1.121× | +2.30% | 1.188× | 1.173× | +1.26% |
| bicg | 1.114× | 1.046× | +6.49% | 1.130× | 1.188× | -4.86% |
| atax | 1.012× | 1.012× | +0.00% | 1.122× | 1.175× | -4.48% |
| deriche | 1.680× | 0.999× | +68.12% | 1.716× | 0.983× | +74.53% |
| seidel-2d | 0.992× | 0.992× | +0.02% | 0.977× | 0.989× | -1.20% |
| nussinov | 0.910× | 0.923× | -1.39% | 0.896× | 0.848× | +5.76% |
| gemm | 0.845× | 0.855× | -1.18% | 0.961× | 0.971× | -0.99% |
| doitgen | 0.769× | 0.781× | -1.59% | 0.736× | 0.722× | +1.94% |
| covariance | 0.752× | 0.746× | +0.82% | 0.991× | 1.037× | -4.49% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.174× | 23.294× | -0.51% | 24.837× | 24.795× | +0.17% |
| adi | 20.278× | 20.474× | -0.96% | 20.273× | 20.418× | -0.71% |
| ludcmp | 20.064× | 20.283× | -1.08% | 22.462× | 22.470× | -0.04% |
| jacobi-2d | 15.557× | 15.549× | +0.06% | 14.720× | 14.816× | -0.65% |
| jacobi-1d | 10.645× | 10.552× | +0.88% | 9.553× | 9.780× | -2.32% |
| heat-3d | 9.838× | 9.972× | -1.35% | 10.082× | 9.860× | +2.25% |
| floyd-warshall | 8.683× | 8.689× | -0.07% | 7.668× | 7.682× | -0.18% |
| fdtd-2d | 7.317× | 7.411× | -1.26% | 7.346× | 7.364× | -0.25% |
| gemver | 3.767× | 3.697× | +1.89% | 3.269× | 3.215× | +1.67% |
| symm | 2.659× | 1.958× | +35.79% | 1.767× | 1.773× | -0.33% |
| syr2k | 1.848× | 1.826× | +1.24% | 1.738× | 1.694× | +2.61% |
| gesummv | 1.626× | 1.747× | -6.89% | 2.300× | 2.400× | -4.18% |
| trmm | 1.635× | 1.714× | -4.63% | 1.582× | 1.582× | +0.00% |
| trisolv | 1.639× | 1.639× | -0.02% | 2.145× | 2.124× | +0.99% |
| syrk | 1.598× | 1.546× | +3.35% | 1.405× | 1.425× | -1.38% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.538× | 1.526× | +0.81% |
| 3mm | 1.295× | 1.319× | -1.85% |
| atax | 1.018× | 0.982× | +3.64% |
| doitgen | 0.701× | 0.667× | +5.20% |
| gemm | 0.629× | 0.639× | -1.56% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 2/5 | 3/5 | atax (0.982×), doitgen (0.667×), gemm (0.639×) |
| Holdout | 0/15 | — | — | No direct measurement |
