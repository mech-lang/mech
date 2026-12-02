# Complete-call and compiled-entry PolyBench timings

The optimization set selected eliminating consecutive inverse transposes and carrying operand addresses in symmetric products. The independent holdout ran after PR #1001 commit `eab8a54fd7` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The optimization programs whose whole-call binaries changed were correlation, covariance, deriche. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `3c5df14752f6459ec3b6758e1334b48aead16bae`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.436× | 1.369× | +4.92% | -0.39% to +7.14% |
| Optimization | Compiled entry | 15/15 | 1.495× | 1.441× | +3.70% | +1.94% to +5.51% |
| Holdout | Complete call | 15/15 | 6.580× | 6.535× | +0.68% | -0.59% to +1.41% |
| Holdout | Compiled entry | 15/15 | 6.625× | 6.611× | +0.22% | -0.98% to +1.57% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 4/15 | nussinov (0.959×), covariance (0.772×), doitgen (0.762×), gemm (0.756×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 4/15 | gemm (0.995×), covariance (0.991×), nussinov (0.881×), doitgen (0.726×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.202× | 4.214× | -0.28% | 4.185× | 4.167× | +0.43% |
| deriche | 2.920× | 2.301× | +26.90% | 2.971× | 2.368× | +25.44% |
| mvt | 2.267× | 2.142× | +5.84% | 1.373× | 1.322× | +3.85% |
| cholesky | 1.640× | 1.577× | +4.02% | 1.487× | 1.462× | +1.71% |
| durbin | 1.533× | 1.520× | +0.86% | 1.709× | 1.742× | -1.87% |
| 3mm | 2.053× | 1.485× | +38.19% | 1.831× | 1.746× | +4.86% |
| 2mm | 1.302× | 1.444× | -9.80% | 2.245× | 2.171× | +3.37% |
| correlation | 1.498× | 1.360× | +10.09% | 1.595× | 1.540× | +3.58% |
| atax | 1.321× | 1.345× | -1.76% | 1.775× | 1.638× | +8.39% |
| bicg | 1.151× | 1.279× | -9.97% | 1.125× | 1.153× | -2.37% |
| seidel-2d | 1.066× | 1.040× | +2.59% | 1.028× | 1.041× | -1.20% |
| nussinov | 0.938× | 0.959× | -2.15% | 0.931× | 0.881× | +5.77% |
| covariance | 0.834× | 0.772× | +8.01% | 1.055× | 0.991× | +6.51% |
| doitgen | 0.786× | 0.762× | +3.11% | 0.733× | 0.726× | +0.95% |
| gemm | 0.815× | 0.756× | +7.73% | 0.985× | 0.995× | -1.01% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| jacobi-2d | 28.417× | 28.442× | -0.09% | 27.670× | 27.656× | +0.05% |
| lu | 27.166× | 27.033× | +0.49% | 28.325× | 28.720× | -1.38% |
| ludcmp | 23.938× | 24.240× | -1.25% | 27.966× | 27.901× | +0.23% |
| adi | 20.577× | 20.181× | +1.96% | 20.528× | 20.555× | -0.13% |
| heat-3d | 10.386× | 10.318× | +0.66% | 10.427× | 10.361× | +0.64% |
| jacobi-1d | 10.144× | 9.962× | +1.83% | 9.619× | 9.573× | +0.48% |
| floyd-warshall | 7.609× | 7.560× | +0.65% | 8.085× | 8.109× | -0.29% |
| fdtd-2d | 7.298× | 7.211× | +1.20% | 7.286× | 7.242× | +0.62% |
| gemver | 3.963× | 3.914× | +1.24% | 3.322× | 3.400× | -2.28% |
| trmm | 3.318× | 3.379× | -1.79% | 2.724× | 2.757× | -1.20% |
| symm | 3.024× | 2.970× | +1.80% | 2.715× | 2.697× | +0.65% |
| syr2k | 2.514× | 2.527× | -0.51% | 2.396× | 2.374× | +0.92% |
| syrk | 2.524× | 2.508× | +0.63% | 2.404× | 2.385× | +0.81% |
| gesummv | 1.986× | 1.919× | +3.50% | 2.443× | 2.366× | +3.26% |
| trisolv | 1.682× | 1.683× | -0.02% | 2.262× | 2.240× | +0.98% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.500× | 1.488× | +0.79% |
| 3mm | 1.268× | 1.307× | -3.01% |
| gemm | 0.647× | 0.667× | -2.97% |
| doitgen | 0.653× | 0.633× | +3.16% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.667×), doitgen (0.633×) |
| Holdout | 0/15 | — | — | No direct measurement |
