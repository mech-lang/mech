# Complete-call and compiled-entry PolyBench timings

The optimization set selected streaming completed producer dots into the transposed consumer. The independent holdout ran after PR #1001 commit `9edc66424e` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were atax. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `5b5b5a43899eb5fa3fe887b9be9b74cc9264b636`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.274× | 1.290× | -1.24% | -3.43% to +4.10% |
| Optimization | Compiled entry | 15/15 | 1.355× | 1.345× | +0.72% | -1.39% to +2.54% |
| Holdout | Complete call | 15/15 | 5.515× | 5.444× | +1.29% | -1.29% to +2.47% |
| Holdout | Compiled entry | 15/15 | 5.439× | 5.436× | +0.05% | -1.83% to +1.28% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 5/15 | 6/15 | seidel-2d (0.993×), atax (0.963×), nussinov (0.864×), doitgen (0.831×), gemm (0.817×), covariance (0.748×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 4/15 | seidel-2d (0.987×), gemm (0.975×), nussinov (0.851×), doitgen (0.757×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.202× | 3.036× | +5.49% | 3.128× | 3.061× | +2.18% |
| 3mm | 1.634× | 2.237× | -26.94% | 1.775× | 1.825× | -2.73% |
| deriche | 2.098× | 2.089× | +0.44% | 2.140× | 2.137× | +0.10% |
| mvt | 2.000× | 1.947× | +2.70% | 1.323× | 1.387× | -4.63% |
| cholesky | 1.537× | 1.544× | -0.43% | 1.442× | 1.476× | -2.35% |
| durbin | 1.365× | 1.432× | -4.69% | 1.566× | 1.501× | +4.31% |
| 2mm | 1.305× | 1.371× | -4.77% | 2.377× | 2.325× | +2.24% |
| correlation | 1.091× | 1.144× | -4.56% | 1.182× | 1.192× | -0.85% |
| bicg | 1.223× | 1.136× | +7.64% | 1.103× | 1.147× | -3.85% |
| seidel-2d | 0.992× | 0.993× | -0.20% | 0.985× | 0.987× | -0.20% |
| atax | 1.037× | 0.963× | +7.66% | 1.293× | 1.138× | +13.64% |
| nussinov | 0.873× | 0.864× | +1.13% | 0.909× | 0.851× | +6.86% |
| doitgen | 0.843× | 0.831× | +1.48% | 0.722× | 0.757× | -4.60% |
| gemm | 0.822× | 0.817× | +0.63% | 0.950× | 0.975× | -2.57% |
| covariance | 0.758× | 0.748× | +1.27% | 1.089× | 1.038× | +4.97% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.989× | 22.971× | +0.08% | 23.538× | 23.677× | -0.59% |
| adi | 20.393× | 20.427× | -0.16% | 20.588× | 20.444× | +0.71% |
| ludcmp | 20.226× | 20.347× | -0.60% | 22.559× | 22.870× | -1.36% |
| jacobi-2d | 15.505× | 15.696× | -1.22% | 14.586× | 14.630× | -0.30% |
| jacobi-1d | 10.826× | 10.555× | +2.58% | 10.000× | 10.333× | -3.22% |
| heat-3d | 9.959× | 9.868× | +0.92% | 9.902× | 9.954× | -0.53% |
| floyd-warshall | 8.705× | 8.679× | +0.30% | 7.586× | 7.688× | -1.33% |
| fdtd-2d | 7.439× | 7.352× | +1.19% | 7.209× | 7.227× | -0.25% |
| gemver | 3.754× | 3.954× | -5.06% | 3.466× | 3.389× | +2.28% |
| symm | 2.349× | 2.006× | +17.11% | 1.772× | 1.817× | -2.46% |
| gesummv | 2.014× | 1.918× | +5.04% | 2.592× | 2.449× | +5.84% |
| syr2k | 1.788× | 1.794× | -0.35% | 1.698× | 1.702× | -0.19% |
| trisolv | 1.687× | 1.731× | -2.55% | 2.145× | 2.104× | +1.97% |
| trmm | 1.591× | 1.583× | +0.47% | 1.601× | 1.575× | +1.67% |
| syrk | 1.516× | 1.468× | +3.22% | 1.345× | 1.360× | -1.12% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.500× | 1.525× | -1.65% |
| 3mm | 1.314× | 1.266× | +3.84% |
| atax | 1.115× | 0.984× | +13.36% |
| doitgen | 0.678× | 0.658× | +3.13% |
| gemm | 0.657× | 0.647× | +1.53% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 2/5 | 3/5 | atax (0.984×), doitgen (0.658×), gemm (0.647×) |
| Holdout | 0/15 | — | — | No direct measurement |
