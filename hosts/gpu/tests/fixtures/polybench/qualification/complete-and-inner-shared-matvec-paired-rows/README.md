# Complete-call and compiled-entry PolyBench timings

The optimization set selected pairing independent forward accumulators in the existing shared matrix-vector traversal. The independent holdout ran after PR #1001 commit `672a880ab7` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were bicg, mvt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `eb6d1b8c80d2aac0f6bfa4050ae4100a2cce8ac4`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.178× | 1.164× | +1.20% | -2.77% to +3.52% |
| Optimization | Compiled entry | 15/15 | 1.206× | 1.206× | +0.02% | -2.10% to +1.30% |
| Holdout | Complete call | 15/15 | 5.462× | 5.520× | -1.05% | -2.65% to +0.90% |
| Holdout | Compiled entry | 15/15 | 5.486× | 5.456× | +0.55% | -0.52% to +1.92% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 8/15 | deriche (0.997×), seidel-2d (0.994×), correlation (0.936×), nussinov (0.915×), atax (0.902×), doitgen (0.870×), gemm (0.814×), covariance (0.780×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 5/15 | deriche (0.999×), seidel-2d (0.987×), gemm (0.970×), nussinov (0.831×), doitgen (0.733×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.994× | 3.024× | -0.99% | 2.558× | 2.595× | -1.41% |
| mvt | 2.089× | 2.035× | +2.65% | 1.354× | 1.262× | +7.29% |
| cholesky | 1.533× | 1.510× | +1.55% | 1.360× | 1.381× | -1.54% |
| 3mm | 1.654× | 1.469× | +12.60% | 1.835× | 1.843× | -0.44% |
| 2mm | 1.372× | 1.310× | +4.74% | 2.190× | 2.226× | -1.62% |
| durbin | 1.243× | 1.229× | +1.11% | 1.258× | 1.273× | -1.25% |
| bicg | 1.128× | 1.047× | +7.79% | 1.054× | 1.081× | -2.52% |
| deriche | 0.986× | 0.997× | -1.14% | 0.985× | 0.999× | -1.31% |
| seidel-2d | 0.991× | 0.994× | -0.24% | 0.984× | 0.987× | -0.32% |
| correlation | 0.957× | 0.936× | +2.32% | 0.990× | 1.015× | -2.47% |
| nussinov | 0.921× | 0.915× | +0.65% | 0.853× | 0.831× | +2.66% |
| atax | 0.926× | 0.902× | +2.69% | 1.111× | 1.047× | +6.07% |
| doitgen | 0.777× | 0.870× | -10.70% | 0.712× | 0.733× | -2.78% |
| gemm | 0.834× | 0.814× | +2.46% | 0.945× | 0.970× | -2.59% |
| covariance | 0.737× | 0.780× | -5.56% | 1.081× | 1.047× | +3.17% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.647× | 22.749× | -0.45% | 23.690× | 23.892× | -0.84% |
| adi | 20.090× | 20.429× | -1.66% | 20.269× | 20.535× | -1.30% |
| ludcmp | 20.208× | 20.304× | -0.48% | 23.120× | 23.181× | -0.27% |
| jacobi-2d | 15.676× | 15.745× | -0.44% | 14.505× | 14.516× | -0.08% |
| jacobi-1d | 11.770× | 11.619× | +1.30% | 10.686× | 10.585× | +0.95% |
| heat-3d | 9.953× | 9.933× | +0.20% | 9.926× | 9.912× | +0.13% |
| floyd-warshall | 8.734× | 8.662× | +0.84% | 7.642× | 7.621× | +0.27% |
| fdtd-2d | 7.408× | 7.299× | +1.49% | 7.272× | 7.363× | -1.25% |
| gemver | 3.817× | 3.939× | -3.11% | 3.630× | 3.416× | +6.27% |
| symm | 2.047× | 2.130× | -3.90% | 1.839× | 1.868× | -1.54% |
| gesummv | 1.891× | 1.838× | +2.91% | 2.459× | 2.380× | +3.35% |
| syr2k | 1.773× | 1.838× | -3.55% | 1.767× | 1.729× | +2.21% |
| trisolv | 1.638× | 1.725× | -5.04% | 2.060× | 2.020× | +1.97% |
| trmm | 1.644× | 1.651× | -0.45% | 1.594× | 1.600× | -0.41% |
| syrk | 1.490× | 1.537× | -3.00% | 1.359× | 1.371× | -0.85% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.530× | 1.470× | +4.09% |
| 3mm | 1.331× | 1.314× | +1.25% |
| atax | 0.877× | 0.893× | -1.78% |
| doitgen | 0.646× | 0.660× | -2.05% |
| gemm | 0.663× | 0.639× | +3.87% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.893×), doitgen (0.660×), gemm (0.639×) |
| Holdout | 0/15 | — | — | No direct measurement |
