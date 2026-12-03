# Complete-call and compiled-entry PolyBench timings

The optimization set selected accumulating ordered variance while centering columns and eliminating the normalization scale buffer. The independent holdout ran after PR #1001 commit `82cd5edc67` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were correlation. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `f828fbb2f7abea54b80f206721747627a3d54834`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.216× | 1.200× | +1.39% | -1.64% to +4.64% |
| Optimization | Compiled entry | 15/15 | 1.245× | 1.241× | +0.31% | -1.89% to +2.83% |
| Holdout | Complete call | 15/15 | 5.464× | 5.504× | -0.74% | -2.01% to +1.94% |
| Holdout | Compiled entry | 15/15 | 5.457× | 5.512× | -0.99% | -2.85% to +1.48% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 6/15 | 8/15 | seidel-2d (0.991×), deriche (0.979×), atax (0.950×), nussinov (0.942×), correlation (0.924×), doitgen (0.820×), gemm (0.802×), covariance (0.786×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 5/15 | 4/15 | seidel-2d (0.987×), gemm (0.940×), nussinov (0.896×), doitgen (0.760×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.111× | 3.123× | -0.37% | 3.048× | 3.196× | -4.65% |
| mvt | 2.273× | 2.073× | +9.67% | 1.400× | 1.366× | +2.43% |
| 3mm | 2.000× | 1.958× | +2.14% | 1.851× | 1.835× | +0.90% |
| cholesky | 1.515× | 1.512× | +0.22% | 1.411× | 1.380× | +2.23% |
| 2mm | 1.247× | 1.330× | -6.21% | 2.326× | 2.301× | +1.10% |
| durbin | 1.296× | 1.282× | +1.05% | 1.259× | 1.275× | -1.25% |
| bicg | 1.145× | 1.133× | +1.02% | 0.999× | 1.069× | -6.48% |
| seidel-2d | 0.994× | 0.991× | +0.26% | 0.987× | 0.987× | +0.04% |
| deriche | 0.996× | 0.979× | +1.82% | 0.997× | 1.003× | -0.59% |
| atax | 1.038× | 0.950× | +9.29% | 1.138× | 1.138× | +0.00% |
| nussinov | 0.921× | 0.942× | -2.29% | 0.883× | 0.896× | -1.44% |
| correlation | 1.038× | 0.924× | +12.41% | 1.092× | 1.010× | +8.14% |
| doitgen | 0.796× | 0.820× | -2.91% | 0.726× | 0.760× | -4.50% |
| gemm | 0.817× | 0.802× | +1.88% | 1.010× | 0.940× | +7.40% |
| covariance | 0.744× | 0.786× | -5.30% | 1.038× | 1.014× | +2.38% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.118× | 23.179× | -0.26% | 22.570× | 22.519× | +0.22% |
| ludcmp | 20.568× | 20.353× | +1.06% | 22.675× | 22.969× | -1.28% |
| adi | 20.398× | 20.299× | +0.49% | 20.459× | 20.307× | +0.75% |
| jacobi-2d | 15.601× | 15.624× | -0.15% | 14.717× | 14.775× | -0.39% |
| jacobi-1d | 11.703× | 11.605× | +0.85% | 9.739× | 9.647× | +0.95% |
| heat-3d | 10.064× | 9.990× | +0.74% | 9.843× | 9.888× | -0.46% |
| floyd-warshall | 8.648× | 8.733× | -0.98% | 7.688× | 7.629× | +0.76% |
| fdtd-2d | 7.278× | 7.347× | -0.94% | 7.203× | 7.155× | +0.67% |
| gemver | 3.940× | 3.879× | +1.58% | 3.282× | 3.484× | -5.79% |
| symm | 1.970× | 2.278× | -13.51% | 1.925× | 1.826× | +5.38% |
| gesummv | 2.028× | 1.986× | +2.13% | 2.412× | 2.314× | +4.23% |
| syr2k | 1.806× | 1.848× | -2.23% | 1.711× | 1.686× | +1.50% |
| trmm | 1.597× | 1.628× | -1.91% | 1.804× | 1.961× | -8.00% |
| syrk | 1.545× | 1.553× | -0.53% | 1.375× | 1.461× | -5.88% |
| trisolv | 1.467× | 1.414× | +3.74% | 2.145× | 2.292× | -6.39% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.556× | 1.518× | +2.44% |
| 3mm | 1.347× | 1.306× | +3.14% |
| atax | 1.000× | 1.000× | +0.00% |
| gemm | 0.606× | 0.680× | -10.87% |
| doitgen | 0.651× | 0.671× | -3.04% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (1.000×), gemm (0.680×), doitgen (0.671×) |
| Holdout | 0/15 | — | — | No direct measurement |
