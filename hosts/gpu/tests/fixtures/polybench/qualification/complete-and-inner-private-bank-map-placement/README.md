# Complete-call and compiled-entry PolyBench timings

The optimization set selected writing proved complete and same-cell maps directly into their enclosing private phase banks. The independent holdout ran after PR #1001 commit `3de98d91b9` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were gramschmidt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `8b34771a6ec0acde179a9043636b3e7e1ba132aa`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.212× | 1.215× | -0.23% | -3.45% to +3.33% |
| Optimization | Compiled entry | 15/15 | 1.244× | 1.225× | +1.61% | +0.19% to +4.05% |
| Holdout | Complete call | 15/15 | 5.559× | 5.534× | +0.44% | -0.95% to +2.24% |
| Holdout | Compiled entry | 15/15 | 5.499× | 5.448× | +0.94% | -0.88% to +1.85% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 8/15 | seidel-2d (0.994×), deriche (0.983×), atax (0.975×), nussinov (0.961×), correlation (0.929×), gemm (0.811×), covariance (0.770×), doitgen (0.729×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 4/15 | seidel-2d (0.987×), gemm (0.946×), nussinov (0.876×), doitgen (0.731×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.141× | 3.305× | -4.98% | 3.097× | 2.634× | +17.60% |
| mvt | 2.529× | 2.372× | +6.63% | 1.323× | 1.291× | +2.49% |
| 3mm | 1.994× | 2.217× | -10.08% | 1.775× | 1.842× | -3.62% |
| cholesky | 1.505× | 1.519× | -0.89% | 1.408× | 1.418× | -0.68% |
| 2mm | 1.343× | 1.316× | +2.05% | 2.269× | 2.220× | +2.20% |
| durbin | 1.237× | 1.211× | +2.16% | 1.226× | 1.226× | +0.06% |
| bicg | 1.165× | 1.141× | +2.10% | 1.114× | 1.114× | +0.00% |
| seidel-2d | 0.974× | 0.994× | -2.09% | 0.988× | 0.987× | +0.14% |
| deriche | 0.975× | 0.983× | -0.87% | 0.985× | 1.001× | -1.59% |
| atax | 0.962× | 0.975× | -1.34% | 1.172× | 1.241× | -5.57% |
| nussinov | 0.924× | 0.961× | -3.84% | 0.883× | 0.876× | +0.87% |
| correlation | 0.908× | 0.929× | -2.26% | 1.045× | 1.015× | +2.97% |
| gemm | 0.886× | 0.811× | +9.20% | 1.030× | 0.946× | +8.85% |
| covariance | 0.727× | 0.770× | -5.59% | 1.037× | 1.033× | +0.45% |
| doitgen | 0.789× | 0.729× | +8.27% | 0.745× | 0.731× | +1.90% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.661× | 23.580× | +0.34% | 23.591× | 23.774× | -0.77% |
| adi | 20.348× | 20.354× | -0.03% | 20.401× | 20.323× | +0.38% |
| ludcmp | 20.086× | 19.903× | +0.92% | 22.721× | 22.948× | -0.99% |
| jacobi-2d | 15.487× | 15.498× | -0.07% | 14.396× | 14.574× | -1.22% |
| jacobi-1d | 11.604× | 11.504× | +0.87% | 10.535× | 10.287× | +2.41% |
| heat-3d | 10.071× | 9.881× | +1.91% | 10.027× | 9.869× | +1.61% |
| floyd-warshall | 8.785× | 8.728× | +0.66% | 7.638× | 7.669× | -0.40% |
| fdtd-2d | 7.494× | 7.418× | +1.02% | 7.273× | 7.236× | +0.50% |
| gemver | 3.609× | 3.644× | -0.95% | 3.655× | 3.506× | +4.25% |
| symm | 2.473× | 2.563× | -3.51% | 1.822× | 1.764× | +3.25% |
| gesummv | 1.973× | 1.946× | +1.38% | 2.461× | 2.269× | +8.46% |
| syr2k | 1.840× | 1.846× | -0.34% | 1.663× | 1.703× | -2.39% |
| syrk | 1.599× | 1.623× | -1.47% | 1.401× | 1.385× | +1.13% |
| trisolv | 1.586× | 1.546× | +2.59% | 2.152× | 2.130× | +1.03% |
| trmm | 1.579× | 1.526× | +3.45% | 1.678× | 1.724× | -2.67% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.494× | 1.483× | +0.76% |
| 3mm | 1.313× | 1.364× | -3.71% |
| atax | 0.965× | 0.948× | +1.83% |
| gemm | 0.643× | 0.668× | -3.75% |
| doitgen | 0.658× | 0.658× | +0.00% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.948×), gemm (0.668×), doitgen (0.658×) |
| Holdout | 0/15 | — | — | No direct measurement |
