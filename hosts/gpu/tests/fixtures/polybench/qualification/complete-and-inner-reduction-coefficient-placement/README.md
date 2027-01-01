# Complete-call and compiled-entry PolyBench timings

The optimization set selected source-proved column coefficients preserved outside the row loops they serve. The fixed holdout ran after PR #1001 commit `ac9ed42092` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were correlation. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `4d725bfab06def7b0fa7c8711dadbe8b2af2811b`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.064× | 1.043× | +2.07% | -1.56% to +3.95% |
| Optimization | Compiled entry | 15/15 | 1.124× | 1.109× | +1.37% | -1.36% to +4.03% |
| Holdout | Complete call | 15/15 | 5.532× | 5.533× | -0.02% | -1.49% to +0.70% |
| Holdout | Compiled entry | 15/15 | 5.486× | 5.475× | +0.21% | -1.42% to +1.55% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 8/15 | seidel-2d (0.994×), bicg (0.988×), nussinov (0.894×), correlation (0.880×), atax (0.878×), gemm (0.824×), doitgen (0.782×), covariance (0.738×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 9/15 | seidel-2d (0.988×), deriche (0.988×), covariance (0.986×), gemm (0.961×), correlation (0.961×), bicg (0.904×), cholesky (0.875×), nussinov (0.858×), doitgen (0.747×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.012× | 2.066× | -2.61% | 1.664× | 1.634× | +1.86% |
| mvt | 1.945× | 1.891× | +2.86% | 1.203× | 1.187× | +1.33% |
| 2mm | 1.275× | 1.257× | +1.42% | 2.274× | 2.299× | -1.08% |
| durbin | 1.141× | 1.129× | +1.09% | 1.275× | 1.243× | +2.56% |
| 3mm | 1.035× | 1.035× | +0.00% | 1.803× | 1.769× | +1.92% |
| cholesky | 1.034× | 1.010× | +2.34% | 0.875× | 0.875× | -0.01% |
| deriche | 0.981× | 1.002× | -2.07% | 1.012× | 0.988× | +2.52% |
| seidel-2d | 0.992× | 0.994× | -0.30% | 0.985× | 0.988× | -0.32% |
| bicg | 0.964× | 0.988× | -2.37% | 0.918× | 0.904× | +1.53% |
| nussinov | 0.867× | 0.894× | -3.01% | 0.866× | 0.858× | +0.95% |
| correlation | 0.950× | 0.880× | +8.00% | 0.975× | 0.961× | +1.55% |
| atax | 0.902× | 0.878× | +2.77% | 1.179× | 1.072× | +10.00% |
| gemm | 0.819× | 0.824× | -0.61% | 0.975× | 0.961× | +1.54% |
| doitgen | 0.976× | 0.782× | +24.82% | 0.712× | 0.747× | -4.58% |
| covariance | 0.751× | 0.738× | +1.68% | 1.000× | 0.986× | +1.41% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.932× | 23.143× | -0.91% | 23.935× | 23.935× | -0.00% |
| ludcmp | 20.519× | 20.619× | -0.48% | 22.990× | 23.017× | -0.12% |
| adi | 20.131× | 20.317× | -0.92% | 20.720× | 20.647× | +0.35% |
| jacobi-2d | 15.516× | 15.550× | -0.22% | 14.388× | 14.687× | -2.04% |
| jacobi-1d | 10.597× | 10.917× | -2.93% | 9.952× | 9.857× | +0.96% |
| heat-3d | 9.903× | 9.896× | +0.07% | 9.958× | 9.996× | -0.39% |
| floyd-warshall | 8.726× | 8.727× | -0.01% | 7.649× | 7.738× | -1.15% |
| fdtd-2d | 7.265× | 7.202× | +0.87% | 7.290× | 7.254× | +0.50% |
| gemver | 3.812× | 3.718× | +2.53% | 3.465× | 3.465× | +0.00% |
| gesummv | 2.013× | 2.134× | -5.68% | 2.419× | 2.459× | -1.62% |
| trmm | 2.015× | 1.954× | +3.15% | 1.566× | 1.447× | +8.19% |
| symm | 1.871× | 1.876× | -0.31% | 1.733× | 1.846× | -6.16% |
| syr2k | 1.753× | 1.839× | -4.65% | 1.789× | 1.741× | +2.75% |
| trisolv | 1.705× | 1.661× | +2.66% | 2.099× | 2.099× | +0.00% |
| syrk | 1.644× | 1.534× | +7.23% | 1.585× | 1.546× | +2.50% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.548× | 1.476× | +4.86% |
| 3mm | 1.218× | 1.252× | -2.71% |
| atax | 0.931× | 0.897× | +3.78% |
| doitgen | 0.685× | 0.671× | +2.10% |
| gemm | 0.647× | 0.667× | -2.95% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.897×), doitgen (0.671×), gemm (0.667×) |
| Holdout | 0/15 | — | — | No direct measurement |
