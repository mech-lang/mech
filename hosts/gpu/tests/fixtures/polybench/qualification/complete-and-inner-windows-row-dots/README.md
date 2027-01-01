# Complete calls and compiled entries after stencil and row-dot lowering

The optimization set selected the rectangular cell window and ordered row dot. The independent holdout ran after PR #1001 commit `1865890a61` fixed the final compiler, all holdout actors, and every sampling schedule. The Gram range experiment was excluded after its complete-call regression.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `e7659044134f6ffd8bebf4f2b6cbf9bea010cddb`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.779× | 1.705× | +4.33% | +1.07% to +8.15% |
| Optimization | Compiled entry | 15/15 | 1.872× | 1.797× | +4.17% | +2.59% to +6.19% |
| Holdout | Complete call | 15/15 | 6.502× | 6.489× | +0.19% | -1.34% to +1.41% |
| Holdout | Compiled entry | 15/15 | 6.697× | 6.644× | +0.79% | -0.58% to +2.41% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 3/15 | 3/15 | doitgen (0.828×), gemm (0.806×), covariance (0.762×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 2/15 | 2/15 | gemm (0.961×), doitgen (0.750×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.034× | 4.127× | -2.25% | 4.047× | 4.222× | -4.16% |
| deriche | 2.880× | 2.899× | -0.64% | 2.997× | 2.993× | +0.15% |
| mvt | 2.545× | 2.618× | -2.78% | 1.918× | 2.098× | -8.57% |
| correlation | 2.378× | 2.432× | -2.24% | 2.817× | 2.862× | -1.55% |
| seidel-2d | 2.466× | 2.392× | +3.10% | 2.563× | 2.419× | +5.96% |
| 3mm | 2.120× | 2.329× | -9.00% | 1.794× | 1.835× | -2.25% |
| nussinov | 1.889× | 1.918× | -1.50% | 1.765× | 1.777× | -0.64% |
| cholesky | 3.210× | 1.571× | +104.39% | 3.056× | 1.472× | +107.70% |
| bicg | 1.494× | 1.506× | -0.79% | 1.520× | 1.440× | +5.56% |
| durbin | 1.487× | 1.488× | -0.02% | 1.738× | 1.804× | -3.66% |
| atax | 1.500× | 1.474× | +1.77% | 1.610× | 1.563× | +3.00% |
| 2mm | 1.376× | 1.395× | -1.34% | 2.252× | 2.337× | -3.62% |
| doitgen | 0.828× | 0.828× | -0.02% | 0.722× | 0.750× | -3.69% |
| gemm | 0.821× | 0.806× | +1.84% | 0.971× | 0.961× | +1.03% |
| covariance | 0.814× | 0.762× | +6.82% | 1.116× | 1.098× | +1.70% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| jacobi-2d | 28.625× | 28.650× | -0.09% | 27.475× | 27.480× | -0.02% |
| lu | 27.873× | 28.066× | -0.69% | 28.303× | 27.897× | +1.45% |
| ludcmp | 24.042× | 24.528× | -1.98% | 27.010× | 27.759× | -2.70% |
| adi | 20.325× | 20.248× | +0.38% | 20.519× | 20.326× | +0.95% |
| heat-3d | 10.492× | 10.313× | +1.74% | 10.294× | 10.280× | +0.14% |
| jacobi-1d | 10.279× | 10.007× | +2.73% | 10.435× | 10.236× | +1.94% |
| floyd-warshall | 7.493× | 7.526× | -0.43% | 8.104× | 8.128× | -0.29% |
| fdtd-2d | 7.493× | 7.465× | +0.37% | 7.221× | 7.277× | -0.78% |
| gemver | 3.836× | 3.720× | +3.12% | 3.344× | 3.200× | +4.51% |
| trmm | 3.461× | 3.437× | +0.68% | 2.628× | 2.782× | -5.53% |
| symm | 2.917× | 2.935× | -0.61% | 2.806× | 2.683× | +4.56% |
| syr2k | 2.516× | 2.586× | -2.72% | 2.457× | 2.401× | +2.32% |
| syrk | 2.565× | 2.522× | +1.72% | 2.466× | 2.643× | -6.69% |
| gesummv | 1.623× | 1.733× | -6.35% | 2.709× | 2.479× | +9.28% |
| trisolv | 1.638× | 1.551× | +5.61% | 2.229× | 2.145× | +3.89% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.536× | 1.464× | +4.90% |
| 3mm | 1.309× | 1.382× | -5.29% |
| gemm | 0.635× | 0.640× | -0.73% |
| doitgen | 0.667× | 0.633× | +5.23% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.640×), doitgen (0.633×) |
| Holdout | 0/15 | — | — | No direct measurement |
