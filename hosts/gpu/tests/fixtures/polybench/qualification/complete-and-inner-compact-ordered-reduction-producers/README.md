# Complete-call and compiled-entry PolyBench timings

The compact entry evaluates pointwise producers inside ordered sums and applies the scalar continuation before storing the result. The independent holdout ran after PR #1001 commit `9bce2f20ea` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Correlation was the only optimization program whose end-to-end executable changed. All 15 measured programs contribute to the official geometric mean.

All 15 holdout programs produced byte-identical Objects in both source forms. Their end-to-end and compiled-entry executables were also identical across compiler arms. The measured holdout differences reflect timing variation.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `56291f33740676f07e84852c599eaed75c9fae95`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.377× | 1.362× | +1.16% | -2.87% to +3.64% |
| Optimization | Compiled entry | 15/15 | 1.425× | 1.428× | -0.17% | -1.95% to +2.36% |
| Holdout | Complete call | 15/15 | 5.408× | 5.467× | -1.07% | -3.02% to +1.21% |
| Holdout | Compiled entry | 15/15 | 5.531× | 5.480× | +0.93% | -0.48% to +2.08% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 4/15 | nussinov (0.872×), covariance (0.801×), gemm (0.787×), doitgen (0.768×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 2/15 | nussinov (0.892×), doitgen (0.753×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.101× | 4.419× | -7.18% | 4.113× | 4.101× | +0.29% |
| mvt | 2.315× | 2.278× | +1.62% | 1.474× | 1.456× | +1.21% |
| deriche | 2.092× | 2.098× | -0.27% | 2.127× | 2.139× | -0.55% |
| 3mm | 1.796× | 1.632× | +10.05% | 1.866× | 1.857× | +0.43% |
| cholesky | 1.547× | 1.510× | +2.47% | 1.368× | 1.386× | -1.32% |
| durbin | 1.432× | 1.459× | -1.84% | 1.600× | 1.650× | -3.03% |
| atax | 1.381× | 1.405× | -1.71% | 1.587× | 1.651× | -3.88% |
| 2mm | 1.333× | 1.381× | -3.43% | 2.275× | 2.288× | -0.55% |
| correlation | 1.390× | 1.288× | +7.90% | 1.437× | 1.243× | +15.63% |
| bicg | 1.202× | 1.238× | -2.86% | 1.155× | 1.113× | +3.77% |
| seidel-2d | 1.028× | 1.033× | -0.52% | 1.027× | 1.029× | -0.17% |
| nussinov | 0.880× | 0.872× | +0.93% | 0.882× | 0.892× | -1.16% |
| covariance | 0.827× | 0.801× | +3.25% | 1.005× | 1.061× | -5.33% |
| gemm | 0.820× | 0.787× | +4.31% | 0.970× | 1.005× | -3.51% |
| doitgen | 0.816× | 0.768× | +6.20% | 0.732× | 0.753× | -2.78% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.851× | 22.938× | -0.38% | 24.194× | 24.016× | +0.74% |
| adi | 20.376× | 20.356× | +0.10% | 20.537× | 20.497× | +0.20% |
| ludcmp | 20.512× | 20.341× | +0.84% | 23.048× | 22.666× | +1.69% |
| jacobi-2d | 15.921× | 15.623× | +1.91% | 14.768× | 14.517× | +1.73% |
| jacobi-1d | 10.507× | 10.555× | -0.46% | 10.634× | 10.586× | +0.45% |
| heat-3d | 10.042× | 9.963× | +0.79% | 9.997× | 10.102× | -1.04% |
| floyd-warshall | 8.688× | 8.750× | -0.71% | 7.628× | 7.636× | -0.10% |
| fdtd-2d | 7.335× | 7.403× | -0.93% | 7.388× | 7.258× | +1.80% |
| gemver | 3.986× | 3.986× | +0.00% | 3.572× | 3.595× | -0.66% |
| symm | 1.888× | 2.147× | -12.05% | 1.798× | 1.820× | -1.24% |
| gesummv | 2.030× | 2.030× | +0.00% | 2.425× | 2.552× | -4.98% |
| syr2k | 1.886× | 1.803× | +4.58% | 1.789× | 1.714× | +4.41% |
| trmm | 1.538× | 1.600× | -3.84% | 1.622× | 1.564× | +3.69% |
| syrk | 1.471× | 1.545× | -4.82% | 1.357× | 1.333× | +1.76% |
| trisolv | 1.487× | 1.487× | +0.02% | 2.234× | 2.106× | +6.06% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.641× | 1.538× | +6.68% |
| 3mm | 1.356× | 1.406× | -3.60% |
| doitgen | 0.651× | 0.657× | -1.02% |
| gemm | 0.638× | 0.634× | +0.77% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | doitgen (0.657×), gemm (0.634×) |
| Holdout | 0/15 | — | — | No direct measurement |
