# Complete-call and compiled-entry PolyBench timings

The optimization set selected publishing a fully private tagged matrix phase at its exact terminal constructor. The independent holdout ran after PR #1001 commit `7d805168eb` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were gramschmidt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `18790529a421917849ba2b4c1f831b118aab0a5b`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.364× | 1.342× | +1.69% | -2.10% to +6.45% |
| Optimization | Compiled entry | 15/15 | 1.438× | 1.376× | +4.47% | +2.40% to +6.04% |
| Holdout | Complete call | 15/15 | 5.547× | 5.525× | +0.40% | -1.25% to +3.28% |
| Holdout | Compiled entry | 15/15 | 5.449× | 5.431× | +0.32% | -1.86% to +2.15% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 5/15 | 5/15 | seidel-2d (0.994×), nussinov (0.888×), gemm (0.826×), doitgen (0.821×), covariance (0.770×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 5/15 | covariance (<1.000×), seidel-2d (0.990×), gemm (0.935×), nussinov (0.851×), doitgen (0.731×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.102× | 3.281× | +25.01% | 4.153× | 3.080× | +34.85% |
| mvt | 2.370× | 2.110× | +12.32% | 1.482× | 1.430× | +3.64% |
| deriche | 2.099× | 2.086× | +0.61% | 2.143× | 2.163× | -0.95% |
| 3mm | 1.921× | 2.031× | -5.41% | 1.914× | 1.914× | +0.01% |
| cholesky | 1.630× | 1.597× | +2.11% | 1.415× | 1.406× | +0.67% |
| durbin | 1.413× | 1.440× | -1.87% | 1.581× | 1.484× | +6.55% |
| atax | 1.354× | 1.354× | +0.02% | 1.825× | 1.790× | +1.98% |
| correlation | 1.250× | 1.292× | -3.29% | 1.325× | 1.306× | +1.49% |
| 2mm | 1.372× | 1.274× | +7.63% | 2.092× | 2.057× | +1.67% |
| bicg | 1.172× | 1.184× | -0.96% | 1.189× | 1.145× | +3.86% |
| seidel-2d | 0.993× | 0.994× | -0.12% | 0.988× | 0.990× | -0.20% |
| nussinov | 0.879× | 0.888× | -1.02% | 0.860× | 0.851× | +1.12% |
| gemm | 0.801× | 0.826× | -2.98% | 1.045× | 0.935× | +11.82% |
| doitgen | 0.827× | 0.821× | +0.74% | 0.731× | 0.731× | +0.02% |
| covariance | 0.742× | 0.770× | -3.65% | 1.052× | 1.000× | +5.19% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.322× | 23.309× | +0.06% | 23.517× | 23.844× | -1.37% |
| ludcmp | 20.775× | 20.597× | +0.86% | 22.405× | 22.645× | -1.06% |
| adi | 20.102× | 20.463× | -1.77% | 20.590× | 20.678× | -0.43% |
| jacobi-2d | 16.078× | 15.777× | +1.91% | 14.655× | 14.606× | +0.34% |
| jacobi-1d | 11.489× | 11.490× | -0.01% | 9.648× | 9.740× | -0.94% |
| heat-3d | 9.855× | 9.880× | -0.25% | 9.998× | 9.914× | +0.85% |
| floyd-warshall | 8.765× | 8.822× | -0.64% | 7.658× | 7.659× | -0.01% |
| fdtd-2d | 7.410× | 7.338× | +0.98% | 7.299× | 7.338× | -0.54% |
| gemver | 3.927× | 3.890× | +0.96% | 3.300× | 3.255× | +1.37% |
| symm | 2.048× | 2.134× | -4.01% | 1.747× | 1.730× | +0.97% |
| gesummv | 2.170× | 2.013× | +7.80% | 2.320× | 2.399× | -3.32% |
| syr2k | 1.859× | 1.833× | +1.40% | 1.672× | 1.707× | -2.04% |
| trmm | 1.565× | 1.687× | -7.24% | 1.892× | 1.824× | +3.71% |
| trisolv | 1.548× | 1.590× | -2.61% | 2.152× | 2.043× | +5.34% |
| syrk | 1.598× | 1.456× | +9.74% | 1.419× | 1.388× | +2.26% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.500× | 1.476× | +1.65% |
| 3mm | 1.369× | 1.319× | +3.74% |
| doitgen | 0.658× | 0.678× | -2.95% |
| gemm | 0.665× | 0.650× | +2.27% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | doitgen (0.678×), gemm (0.650×) |
| Holdout | 0/15 | — | — | No direct measurement |
