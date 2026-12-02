# Complete-call and compiled-entry timings after the Nussinov and Correlation improvements

The optimization set selected two compiler changes. One evaluates the split recurrence in Nussinov through ordered native loads and comparisons. The other updates only the diagonal of an exclusively owned matrix in Correlation. The independent holdout ran after PR #1001 commit `e0f7c9badc` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `c9ab0f1565afbfdb2ac03239a43b901177303490`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.577× | 1.498× | +5.30% | +2.73% to +8.11% |
| Optimization | Compiled entry | 15/15 | 1.688× | 1.554× | +8.63% | +7.47% to +11.00% |
| Holdout | Complete call | 15/15 | 6.496× | 6.559× | -0.97% | -1.77% to +0.27% |
| Holdout | Compiled entry | 15/15 | 6.667× | 6.607× | +0.91% | -0.17% to +2.14% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 3/15 | 4/15 | nussinov (0.885×), gemm (0.848×), doitgen (0.818×), covariance (0.807×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 2/15 | 3/15 | gemm (0.946×), nussinov (0.911×), doitgen (0.722×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.257× | 4.322× | -1.49% | 4.205× | 4.145× | +1.45% |
| deriche | 2.868× | 2.919× | -1.72% | 2.994× | 2.977× | +0.59% |
| mvt | 2.722× | 2.723× | -0.02% | 1.969× | 1.905× | +3.32% |
| 3mm | 1.401× | 2.198× | -36.24% | 1.718× | 1.822× | -5.75% |
| bicg | 1.488× | 1.624× | -8.42% | 1.486× | 1.472× | +0.93% |
| cholesky | 1.650× | 1.620× | +1.85% | 1.418× | 1.500× | -5.49% |
| durbin | 1.507× | 1.493× | +0.90% | 1.711× | 1.727× | -0.92% |
| correlation | 2.440× | 1.474× | +65.50% | 2.879× | 1.646× | +74.85% |
| atax | 1.462× | 1.397× | +4.62% | 1.789× | 1.825× | -1.94% |
| 2mm | 1.481× | 1.368× | +8.28% | 2.214× | 2.155× | +2.77% |
| seidel-2d | 1.029× | 1.033× | -0.31% | 1.040× | 1.025× | +1.48% |
| nussinov | 1.785× | 0.885× | +101.79% | 1.821× | 0.911× | +99.92% |
| gemm | 0.818× | 0.848× | -3.57% | 0.932× | 0.946× | -1.55% |
| doitgen | 0.860× | 0.818× | +5.14% | 0.750× | 0.722× | +3.83% |
| covariance | 0.788× | 0.807× | -2.32% | 1.113× | 1.104× | +0.86% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| jacobi-2d | 28.439× | 28.413× | +0.09% | 27.502× | 27.683× | -0.66% |
| lu | 27.816× | 28.081× | -0.95% | 29.379× | 29.286× | +0.32% |
| ludcmp | 24.266× | 24.360× | -0.39% | 27.745× | 27.492× | +0.92% |
| adi | 20.265× | 20.035× | +1.15% | 20.733× | 20.651× | +0.40% |
| heat-3d | 10.316× | 10.426× | -1.06% | 10.393× | 10.374× | +0.19% |
| jacobi-1d | 10.008× | 10.144× | -1.35% | 10.038× | 10.036× | +0.01% |
| floyd-warshall | 7.585× | 7.581× | +0.05% | 8.165× | 8.079× | +1.06% |
| fdtd-2d | 7.304× | 7.304× | +0.00% | 7.512× | 7.439× | +0.98% |
| gemver | 3.869× | 3.798× | +1.88% | 3.707× | 3.646× | +1.68% |
| trmm | 3.256× | 3.318× | -1.87% | 2.647× | 2.621× | +0.99% |
| symm | 3.012× | 3.042× | -0.98% | 2.778× | 2.733× | +1.66% |
| syr2k | 2.558× | 2.564× | -0.25% | 2.388× | 2.388× | +0.00% |
| syrk | 2.475× | 2.475× | +0.00% | 2.403× | 2.426× | -0.96% |
| gesummv | 1.930× | 2.071× | -6.79% | 2.236× | 2.127× | +5.13% |
| trisolv | 1.500× | 1.559× | -3.80% | 2.196× | 2.153× | +2.01% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.564× | 1.564× | +0.00% |
| 3mm | 1.353× | 1.328× | +1.90% |
| gemm | 0.632× | 0.627× | +0.81% |
| doitgen | 0.633× | 0.626× | +1.07% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.627×), doitgen (0.626×) |
| Holdout | 0/15 | — | — | No direct measurement |
