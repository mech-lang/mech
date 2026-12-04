# Complete-call and compiled-entry PolyBench timings

The optimization set selected inline registration for the second independently owned F64 result in paired backing. The fixed holdout ran after PR #1001 commit `cd2d0c22cc` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. All 60 Objects match the prior build. MVT alone uses the changed runtime code, and the other 29 linked executables are byte-identical at both boundaries. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Only MVT changes allocation traffic, removing the separate owner registry allocation and release. The compiler matches a shared matrix-vector expression with two proved bias additions. The runtime uses the inline slot when the pair is first to register on the heap. All 15 programs contribute to the optimization geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `2ae5d8c453ead19d94cb94210091dd9ffaea2065`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.037× | 1.023× | +1.42% | -0.33% to +2.91% |
| Optimization | Compiled entry | 15/15 | 1.096× | 1.104× | -0.71% | -2.84% to +1.56% |
| Holdout | Complete call | 15/15 | 5.541× | 5.541× | +0.01% | -1.31% to +0.94% |
| Holdout | Compiled entry | 15/15 | 5.484× | 5.480× | +0.09% | -1.10% to +1.12% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.994×), deriche (0.982×), cholesky (0.976×), nussinov (0.915×), bicg (0.903×), correlation (0.873×), gemm (0.835×), atax (0.829×), doitgen (0.783×), covariance (0.770×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 8/15 | seidel-2d (0.986×), bicg (0.986×), deriche (0.981×), gemm (0.941×), correlation (0.937×), cholesky (0.903×), nussinov (0.860×), doitgen (0.739×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.934× | 2.054× | -5.88% | 1.652× | 1.695× | -2.52% |
| mvt | 1.800× | 1.509× | +19.25% | 1.236× | 1.218× | +1.54% |
| 2mm | 1.310× | 1.371× | -4.42% | 1.704× | 1.679× | +1.46% |
| durbin | 1.108× | 1.135× | -2.37% | 1.291× | 1.275× | +1.25% |
| 3mm | 1.042× | 1.012× | +2.97% | 1.825× | 1.763× | +3.50% |
| seidel-2d | 0.993× | 0.994× | -0.06% | 0.986× | 0.986× | +0.04% |
| deriche | 0.999× | 0.982× | +1.68% | 0.976× | 0.981× | -0.52% |
| cholesky | 0.983× | 0.976× | +0.70% | 0.897× | 0.903× | -0.69% |
| nussinov | 0.930× | 0.915× | +1.60% | 0.856× | 0.860× | -0.44% |
| bicg | 0.951× | 0.903× | +5.35% | 0.957× | 0.986× | -2.96% |
| correlation | 0.928× | 0.873× | +6.27% | 0.904× | 0.937× | -3.59% |
| gemm | 0.845× | 0.835× | +1.21% | 0.941× | 0.941× | -0.01% |
| atax | 0.841× | 0.829× | +1.48% | 1.036× | 1.107× | -6.43% |
| doitgen | 0.747× | 0.783× | -4.62% | 0.733× | 0.739× | -0.94% |
| covariance | 0.773× | 0.770× | +0.42% | 1.061× | 1.061× | +0.01% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.380× | 22.436× | -0.25% | 24.267× | 24.023× | +1.02% |
| ludcmp | 20.013× | 20.136× | -0.61% | 22.885× | 22.906× | -0.09% |
| adi | 20.156× | 20.011× | +0.72% | 20.538× | 20.258× | +1.38% |
| jacobi-2d | 15.633× | 15.659× | -0.16% | 14.311× | 14.213× | +0.69% |
| jacobi-1d | 11.440× | 11.940× | -4.19% | 10.047× | 10.096× | -0.49% |
| heat-3d | 10.179× | 10.014× | +1.64% | 9.895× | 9.901× | -0.06% |
| floyd-warshall | 8.762× | 8.735× | +0.31% | 7.641× | 7.653× | -0.16% |
| fdtd-2d | 7.340× | 7.364× | -0.32% | 7.421× | 7.357× | +0.87% |
| gemver | 3.804× | 3.827× | -0.60% | 3.360× | 3.304× | +1.70% |
| trmm | 2.108× | 2.061× | +2.25% | 1.582× | 1.666× | -5.09% |
| gesummv | 1.920× | 2.000× | -3.97% | 2.459× | 2.319× | +6.04% |
| symm | 1.848× | 1.889× | -2.18% | 1.851× | 1.764× | +4.88% |
| syr2k | 1.796× | 1.814× | -1.04% | 1.753× | 1.740× | +0.73% |
| trisolv | 1.662× | 1.606× | +3.49% | 2.022× | 2.210× | -8.49% |
| syrk | 1.589× | 1.506× | +5.53% | 1.549× | 1.560× | -0.75% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.454× | 1.442× | +0.79% |
| 3mm | 1.242× | 1.225× | +1.39% |
| atax | 0.825× | 0.810× | +1.93% |
| doitgen | 0.662× | 0.676× | -2.01% |
| gemm | 0.621× | 0.635× | -2.26% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.810×), doitgen (0.676×), gemm (0.635×) |
| Holdout | 0/15 | — | — | No direct measurement |
