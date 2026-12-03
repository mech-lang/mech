# Complete-call and compiled-entry PolyBench timings

The optimization set selected validation of private projection residuals at publication. The fixed holdout ran after PR #1001 commit `c2434c210e` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were gramschmidt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `c240863ce6a85dbef3d0e170a98875ea28d3ca5c`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.174× | 1.149× | +2.21% | -2.53% to +5.60% |
| Optimization | Compiled entry | 15/15 | 1.219× | 1.209× | +0.82% | -1.37% to +2.23% |
| Holdout | Complete call | 15/15 | 5.508× | 5.371× | +2.55% | +0.43% to +3.56% |
| Holdout | Compiled entry | 15/15 | 5.402× | 5.408× | -0.11% | -0.78% to +1.45% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 8/15 | deriche (0.996×), seidel-2d (0.993×), atax (0.974×), nussinov (0.960×), correlation (0.945×), gemm (0.838×), doitgen (0.789×), covariance (0.759×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 4/15 | gemm (0.995×), seidel-2d (0.990×), nussinov (0.958×), doitgen (0.719×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.170× | 2.370× | +33.75% | 2.561× | 2.693× | -4.92% |
| mvt | 2.037× | 2.037× | +0.00% | 1.273× | 1.227× | +3.70% |
| 3mm | 1.946× | 1.470× | +32.38% | 1.844× | 1.836× | +0.46% |
| cholesky | 1.477× | 1.463× | +0.92% | 1.366× | 1.311× | +4.23% |
| 2mm | 1.309× | 1.391× | -5.88% | 2.329× | 2.304× | +1.08% |
| durbin | 1.184× | 1.237× | -4.24% | 1.290× | 1.242× | +3.86% |
| bicg | 0.978× | 1.022× | -4.38% | 1.072× | 1.015× | +5.61% |
| deriche | 0.979× | 0.996× | -1.65% | 1.003× | 1.011× | -0.80% |
| seidel-2d | 0.989× | 0.993× | -0.44% | 0.989× | 0.990× | -0.04% |
| atax | 0.886× | 0.974× | -9.10% | 1.051× | 1.068× | -1.56% |
| nussinov | 0.968× | 0.960× | +0.80% | 0.957× | 0.958× | -0.08% |
| correlation | 0.949× | 0.945× | +0.44% | 1.010× | 1.015× | -0.49% |
| gemm | 0.848× | 0.838× | +1.19% | 0.990× | 0.995× | -0.50% |
| doitgen | 0.771× | 0.789× | -2.31% | 0.712× | 0.719× | -0.98% |
| covariance | 0.768× | 0.759× | +1.26% | 1.043× | 1.009× | +3.29% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.119× | 23.152× | -0.14% | 23.961× | 23.939× | +0.09% |
| ludcmp | 20.750× | 20.920× | -0.81% | 22.640× | 23.051× | -1.78% |
| adi | 20.357× | 20.367× | -0.05% | 20.362× | 20.513× | -0.73% |
| jacobi-2d | 15.865× | 15.727× | +0.88% | 14.977× | 14.667× | +2.12% |
| jacobi-1d | 11.692× | 11.641× | +0.43% | 10.047× | 9.952× | +0.95% |
| heat-3d | 9.976× | 9.832× | +1.47% | 9.908× | 10.054× | -1.45% |
| floyd-warshall | 8.592× | 8.608× | -0.20% | 7.663× | 7.695× | -0.41% |
| fdtd-2d | 7.429× | 7.444× | -0.20% | 7.234× | 7.319× | -1.15% |
| gemver | 3.801× | 3.753× | +1.26% | 3.443× | 3.512× | -1.99% |
| symm | 2.548× | 1.917× | +32.91% | 1.765× | 1.776× | -0.63% |
| gesummv | 1.861× | 1.875× | -0.75% | 2.339× | 2.260× | +3.53% |
| syr2k | 1.796× | 1.843× | -2.55% | 1.700× | 1.732× | -1.84% |
| trmm | 1.577× | 1.561× | +0.99% | 1.593× | 1.542× | +3.30% |
| syrk | 1.520× | 1.453× | +4.57% | 1.343× | 1.309× | +2.62% |
| trisolv | 1.455× | 1.390× | +4.69% | 2.062× | 2.146× | -3.89% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.453× | 1.452× | +0.04% |
| 3mm | 1.314× | 1.330× | -1.24% |
| atax | 0.897× | 0.914× | -1.90% |
| doitgen | 0.637× | 0.644× | -1.07% |
| gemm | 0.631× | 0.631× | -0.02% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.914×), doitgen (0.644×), gemm (0.631×) |
| Holdout | 0/15 | — | — | No direct measurement |
