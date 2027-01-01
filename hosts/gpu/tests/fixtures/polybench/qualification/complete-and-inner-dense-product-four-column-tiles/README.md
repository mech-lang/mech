# Complete-call and compiled-entry PolyBench timings

The optimization set selected four-column SIMD tiles for buffered dense product chains. The fixed holdout ran after PR #1001 commit `d39c84afda` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Two targeted confirmations put 3mm complete calls at 2.230× to 1.029× C (+116.67%, 95% interval +65.64% to +131.17%). Compiled entry moved from 1.832× to 1.680× C (+9.04%, interval -1.49% to +13.31%). In the reached four-row loops, left-matrix loads fell from 10,272 to 5,632. [Targeted confirmations](../component-dense-product-four-column-tiles/README.md)

Optimization programs with changed whole-call binaries were 3mm. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `97360a6d589a8f2546fb4b11e6f3ce0cdb5829fd`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.122× | 1.056× | +6.25% | +1.94% to +7.98% |
| Optimization | Compiled entry | 15/15 | 1.129× | 1.136× | -0.62% | -2.39% to +1.74% |
| Holdout | Complete call | 15/15 | 5.492× | 5.545× | -0.95% | -2.14% to -0.05% |
| Holdout | Compiled entry | 15/15 | 5.427× | 5.388× | +0.74% | -0.58% to +1.86% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 10/15 | seidel-2d (0.993×), correlation (0.992×), deriche (0.991×), cholesky (0.950×), bicg (0.927×), atax (0.923×), nussinov (0.890×), gemm (0.830×), doitgen (0.796×), covariance (0.740×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 5/15 | seidel-2d (0.987×), deriche (0.982×), cholesky (0.864×), nussinov (0.859×), doitgen (0.803×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.976× | 2.102× | -6.02% | 1.729× | 1.675× | +3.24% |
| mvt | 1.796× | 1.889× | -4.92% | 1.317× | 1.238× | +6.40% |
| 2mm | 1.346× | 1.346× | +0.00% | 2.079× | 2.124× | -2.16% |
| durbin | 1.189× | 1.149× | +3.53% | 1.324× | 1.275× | +3.83% |
| 3mm | 2.202× | 1.066× | +106.66% | 1.873× | 1.738× | +7.82% |
| seidel-2d | 0.990× | 0.993× | -0.26% | 0.989× | 0.987× | +0.14% |
| correlation | 0.962× | 0.992× | -3.02% | 0.975× | 1.020× | -4.42% |
| deriche | 0.966× | 0.991× | -2.52% | 0.984× | 0.982× | +0.22% |
| cholesky | 1.003× | 0.950× | +5.63% | 0.855× | 0.864× | -1.08% |
| bicg | 1.012× | 0.927× | +9.15% | 0.886× | 1.000× | -11.45% |
| atax | 0.935× | 0.923× | +1.33% | 1.070× | 1.052× | +1.65% |
| nussinov | 0.894× | 0.890× | +0.51% | 0.864× | 0.859× | +0.62% |
| gemm | 0.875× | 0.830× | +5.42% | 0.995× | 1.030× | -3.37% |
| doitgen | 0.870× | 0.796× | +9.32% | 0.775× | 0.803× | -3.49% |
| covariance | 0.752× | 0.740× | +1.71% | 1.023× | 1.083× | -5.56% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.236× | 23.570× | -1.42% | 23.235× | 23.168× | +0.29% |
| adi | 20.247× | 20.357× | -0.54% | 20.557× | 20.471× | +0.42% |
| ludcmp | 19.624× | 19.883× | -1.30% | 22.305× | 22.170× | +0.61% |
| jacobi-2d | 15.517× | 15.528× | -0.07% | 14.396× | 14.317× | +0.55% |
| jacobi-1d | 10.463× | 10.509× | -0.44% | 9.639× | 9.683× | -0.46% |
| heat-3d | 9.901× | 9.902× | -0.01% | 9.916× | 9.960× | -0.44% |
| floyd-warshall | 8.694× | 8.859× | -1.86% | 7.645× | 7.557× | +1.16% |
| fdtd-2d | 7.265× | 7.295× | -0.41% | 7.301× | 7.491× | -2.53% |
| gemver | 3.848× | 3.931× | -2.11% | 3.434× | 3.389× | +1.31% |
| gesummv | 2.227× | 2.121× | +4.99% | 2.260× | 2.204× | +2.52% |
| trmm | 1.984× | 2.015× | -1.54% | 1.579× | 1.516× | +4.14% |
| symm | 1.845× | 1.976× | -6.62% | 1.846× | 1.800× | +2.54% |
| syr2k | 1.767× | 1.844× | -4.15% | 1.739× | 1.745× | -0.36% |
| syrk | 1.576× | 1.615× | -2.45% | 1.558× | 1.582× | -1.49% |
| trisolv | 1.525× | 1.463× | +4.22% | 2.083× | 2.022× | +3.01% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.543× | 1.543× | +0.00% |
| 3mm | 1.301× | 1.203× | +8.09% |
| atax | 0.918× | 0.803× | +14.30% |
| doitgen | 0.657× | 0.671× | -2.10% |
| gemm | 0.703× | 0.653× | +7.66% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.803×), doitgen (0.671×), gemm (0.653×) |
| Holdout | 0/15 | — | — | No direct measurement |
