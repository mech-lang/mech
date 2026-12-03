# Complete-call and compiled-entry PolyBench timings

The optimization set selected fusing ordered centering coefficients and reusing private normalization storage. The independent holdout ran after PR #1001 commit `e66286c6ab` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were correlation. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `3e2bec73a997e27dc0c1add7536a56eeaa95cf90`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.347× | 1.332× | +1.18% | -2.20% to +3.81% |
| Optimization | Compiled entry | 15/15 | 1.396× | 1.386× | +0.71% | -1.13% to +2.03% |
| Holdout | Complete call | 15/15 | 5.497× | 5.522× | -0.45% | -2.36% to +2.39% |
| Holdout | Compiled entry | 15/15 | 5.517× | 5.487× | +0.55% | -2.03% to +2.87% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 5/15 | 5/15 | seidel-2d (0.991×), doitgen (0.859×), nussinov (0.853×), gemm (0.795×), covariance (0.745×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 4/15 | gemm (0.995×), seidel-2d (0.987×), nussinov (0.827×), doitgen (0.746×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.148× | 3.183× | -1.11% | 3.131× | 2.982× | +4.99% |
| mvt | 2.236× | 2.127× | +5.17% | 1.467× | 1.350× | +8.68% |
| deriche | 2.124× | 2.119× | +0.27% | 2.121× | 2.134× | -0.65% |
| 3mm | 2.354× | 2.043× | +15.22% | 1.947× | 2.009× | -3.06% |
| cholesky | 1.578× | 1.637× | -3.60% | 1.468× | 1.424× | +3.14% |
| atax | 1.439× | 1.487× | -3.27% | 1.624× | 1.689× | -3.89% |
| 2mm | 1.402× | 1.420× | -1.29% | 2.270× | 2.270× | -0.01% |
| durbin | 1.421× | 1.343× | +5.86% | 1.467× | 1.580× | -7.15% |
| bicg | 1.190× | 1.179× | +0.99% | 1.069× | 1.070× | -0.03% |
| correlation | 1.187× | 1.066× | +11.29% | 1.411× | 1.241× | +13.63% |
| seidel-2d | 0.990× | 0.991× | -0.08% | 0.989× | 0.987× | +0.14% |
| doitgen | 0.736× | 0.859× | -14.28% | 0.781× | 0.746× | +4.60% |
| nussinov | 0.857× | 0.853× | +0.44% | 0.820× | 0.827× | -0.87% |
| gemm | 0.810× | 0.795× | +1.87% | 0.961× | 0.995× | -3.46% |
| covariance | 0.770× | 0.745× | +3.35% | 1.081× | 1.119× | -3.42% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.384× | 23.418× | -0.14% | 24.173× | 23.716× | +1.93% |
| ludcmp | 20.578× | 20.625× | -0.22% | 22.727× | 22.466× | +1.17% |
| adi | 20.402× | 20.383× | +0.10% | 20.319× | 20.343× | -0.12% |
| jacobi-2d | 15.728× | 15.648× | +0.51% | 14.654× | 14.769× | -0.78% |
| jacobi-1d | 10.463× | 10.553× | -0.86% | 10.591× | 10.442× | +1.42% |
| heat-3d | 9.973× | 10.055× | -0.81% | 9.988× | 9.963× | +0.25% |
| floyd-warshall | 8.808× | 8.639× | +1.95% | 7.643× | 7.649× | -0.08% |
| fdtd-2d | 7.441× | 7.478× | -0.49% | 7.279× | 7.270× | +0.12% |
| gemver | 3.662× | 3.720× | -1.56% | 3.524× | 3.548× | -0.68% |
| symm | 2.145× | 2.509× | -14.49% | 1.825× | 1.706× | +6.95% |
| gesummv | 1.959× | 1.920× | +2.07% | 2.542× | 2.500× | +1.68% |
| syr2k | 1.811× | 1.891× | -4.22% | 1.686× | 1.692× | -0.37% |
| trisolv | 1.661× | 1.578× | +5.29% | 2.084× | 2.208× | -5.64% |
| syrk | 1.579× | 1.551× | +1.78% | 1.372× | 1.380× | -0.57% |
| trmm | 1.638× | 1.546× | +5.96% | 1.759× | 1.701× | +3.43% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.547× | 1.524× | +1.56% |
| 3mm | 1.402× | 1.393× | +0.63% |
| doitgen | 0.681× | 0.660× | +3.18% |
| gemm | 0.649× | 0.644× | +0.73% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | doitgen (0.660×), gemm (0.644×) |
| Holdout | 0/15 | — | — | No direct measurement |
