# Complete-call and compiled-entry PolyBench timings

The optimization set selected packed normalized factors in the checked private projection. The fixed holdout ran after PR #1001 commit `c8b5553183` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were gramschmidt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `f4ac2303f7fc2ee00628741ccb4b9f06e5ea2bda`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.119× | 1.106× | +1.21% | -1.97% to +4.53% |
| Optimization | Compiled entry | 15/15 | 1.185× | 1.175× | +0.83% | -0.97% to +2.68% |
| Holdout | Complete call | 15/15 | 5.606× | 5.548× | +1.06% | -0.23% to +1.99% |
| Holdout | Compiled entry | 15/15 | 5.516× | 5.419× | +1.78% | +0.46% to +3.38% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 8/15 | seidel-2d (0.994×), deriche (0.987×), correlation (0.943×), nussinov (0.862×), gemm (0.851×), atax (0.829×), doitgen (0.812×), covariance (0.732×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 7/15 | 9/15 | bicg (<1.000×), covariance (0.995×), deriche (0.993×), correlation (0.990×), seidel-2d (0.986×), gemm (0.975×), cholesky (0.926×), nussinov (0.852×), doitgen (0.736×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.847× | 2.634× | +8.10% | 2.533× | 2.327× | +8.85% |
| 3mm | 2.209× | 1.884× | +17.26% | 1.825× | 1.800× | +1.39% |
| mvt | 1.822× | 1.662× | +9.68% | 1.482× | 1.517× | -2.34% |
| 2mm | 1.346× | 1.346× | +0.02% | 2.247× | 2.309× | -2.67% |
| durbin | 1.171× | 1.157× | +1.17% | 1.274× | 1.291× | -1.26% |
| bicg | 1.047× | 1.046× | +0.05% | 1.014× | 1.000× | +1.47% |
| cholesky | 1.007× | 1.010× | -0.34% | 0.981× | 0.926× | +5.91% |
| seidel-2d | 0.992× | 0.994× | -0.28% | 0.987× | 0.986× | +0.10% |
| deriche | 0.999× | 0.987× | +1.15% | 0.995× | 0.993× | +0.22% |
| correlation | 0.934× | 0.943× | -0.88% | 1.000× | 0.990× | +1.00% |
| nussinov | 0.823× | 0.862× | -4.50% | 0.933× | 0.852× | +9.49% |
| gemm | 0.766× | 0.851× | -9.91% | 0.941× | 0.975× | -3.55% |
| atax | 0.854× | 0.829× | +2.97% | 0.999× | 1.086× | -7.96% |
| doitgen | 0.770× | 0.812× | -5.23% | 0.729× | 0.736× | -0.93% |
| covariance | 0.744× | 0.732× | +1.68% | 1.038× | 0.995× | +4.28% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.346× | 23.789× | -1.86% | 23.578× | 23.501× | +0.33% |
| adi | 20.299× | 20.258× | +0.20% | 20.845× | 20.558× | +1.40% |
| ludcmp | 19.674× | 19.769× | -0.49% | 23.138× | 23.213× | -0.33% |
| jacobi-2d | 15.759× | 15.787× | -0.18% | 14.432× | 14.490× | -0.40% |
| jacobi-1d | 10.871× | 10.553× | +3.01% | 10.497× | 10.447× | +0.48% |
| heat-3d | 9.874× | 9.875× | -0.01% | 9.971× | 10.025× | -0.54% |
| floyd-warshall | 8.785× | 8.681× | +1.20% | 7.685× | 7.595× | +1.20% |
| fdtd-2d | 7.426× | 7.366× | +0.82% | 7.414× | 7.414× | -0.00% |
| gemver | 3.889× | 3.802× | +2.28% | 3.366× | 3.144× | +7.06% |
| trmm | 2.038× | 2.093× | -2.60% | 1.622× | 1.564× | +3.69% |
| symm | 1.982× | 1.970× | +0.61% | 1.855× | 1.826× | +1.60% |
| gesummv | 2.000× | 1.916× | +4.37% | 2.347× | 2.327× | +0.86% |
| syr2k | 1.786× | 1.840× | -2.95% | 1.766× | 1.728× | +2.20% |
| trisolv | 1.771× | 1.714× | +3.32% | 1.999× | 1.920× | +4.12% |
| syrk | 1.662× | 1.528× | +8.77% | 1.621× | 1.538× | +5.39% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.500× | 1.512× | -0.79% |
| 3mm | 1.328× | 1.344× | -1.21% |
| atax | 0.897× | 0.897× | -0.05% |
| doitgen | 0.678× | 0.664× | +2.10% |
| gemm | 0.639× | 0.606× | +5.54% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.897×), doitgen (0.664×), gemm (0.606×) |
| Holdout | 0/15 | — | — | No direct measurement |
