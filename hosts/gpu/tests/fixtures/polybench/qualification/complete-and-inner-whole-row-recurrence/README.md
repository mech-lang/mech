# Complete-call and compiled-entry PolyBench timings

The optimization set selected an ordered loop over consecutive cells of a proved private row recurrence. The fixed holdout ran after PR #1001 commit `22df439f73` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were cholesky. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `baf18e8ec5d633ba29cf48539a79ea4438caa4ca`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.175× | 1.152× | +2.02% | -1.27% to +4.76% |
| Optimization | Compiled entry | 15/15 | 1.224× | 1.195× | +2.40% | +0.52% to +4.69% |
| Holdout | Complete call | 15/15 | 5.472× | 5.471× | +0.01% | -2.56% to +1.50% |
| Holdout | Compiled entry | 15/15 | 5.476× | 5.489× | -0.24% | -1.92% to +1.16% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 8/15 | seidel-2d (0.992×), deriche (0.970×), correlation (0.946×), nussinov (0.897×), atax (0.875×), gemm (0.804×), doitgen (0.765×), covariance (0.731×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 7/15 | deriche (0.989×), seidel-2d (0.977×), correlation (0.976×), cholesky (0.958×), gemm (0.927×), nussinov (0.845×), doitgen (0.736×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| mvt | 2.240× | 2.407× | -6.94% | 1.543× | 1.438× | +7.35% |
| gramschmidt | 2.345× | 2.363× | -0.76% | 2.595× | 2.577× | +0.69% |
| 3mm | 1.982× | 2.308× | -14.10% | 1.912× | 2.018× | -5.22% |
| durbin | 1.217× | 1.271× | -4.21% | 1.194× | 1.194× | +0.00% |
| 2mm | 1.263× | 1.229× | +2.75% | 2.304× | 2.328× | -1.04% |
| bicg | 1.136× | 1.210× | -6.15% | 1.056× | 1.208× | -12.63% |
| cholesky | 1.550× | 1.044× | +48.56% | 1.392× | 0.958× | +45.27% |
| seidel-2d | 0.986× | 0.992× | -0.56% | 0.988× | 0.977× | +1.15% |
| deriche | 0.972× | 0.970× | +0.22% | 0.991× | 0.989× | +0.22% |
| correlation | 0.992× | 0.946× | +4.84% | 0.976× | 0.976× | +0.01% |
| nussinov | 0.908× | 0.897× | +1.20% | 0.898× | 0.845× | +6.36% |
| atax | 0.900× | 0.875× | +2.88% | 1.051× | 1.034× | +1.64% |
| gemm | 0.814× | 0.804× | +1.23% | 0.981× | 0.927× | +5.80% |
| doitgen | 0.833× | 0.765× | +8.84% | 0.736× | 0.736× | +0.02% |
| covariance | 0.756× | 0.731× | +3.40% | 1.024× | 1.071× | -4.42% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.085× | 22.730× | +1.56% | 23.427× | 23.177× | +1.08% |
| adi | 20.412× | 20.425× | -0.06% | 20.487× | 20.605× | -0.58% |
| ludcmp | 19.978× | 20.125× | -0.73% | 21.783× | 21.757× | +0.12% |
| jacobi-2d | 15.731× | 15.999× | -1.68% | 14.750× | 14.340× | +2.86% |
| jacobi-1d | 10.826× | 10.464× | +3.46% | 10.853× | 10.703× | +1.40% |
| heat-3d | 9.986× | 9.873× | +1.14% | 10.030× | 9.868× | +1.64% |
| floyd-warshall | 8.742× | 8.839× | -1.10% | 7.591× | 7.685× | -1.23% |
| fdtd-2d | 7.452× | 7.458× | -0.08% | 7.307× | 7.389× | -1.11% |
| gemver | 3.987× | 4.077× | -2.20% | 3.512× | 3.605× | -2.58% |
| symm | 1.903× | 2.078× | -8.40% | 1.850× | 1.850× | -0.01% |
| gesummv | 1.986× | 1.959× | +1.38% | 2.499× | 2.420× | +3.29% |
| syr2k | 1.813× | 1.855× | -2.26% | 1.698× | 1.704× | -0.37% |
| trisolv | 1.690× | 1.619× | +4.38% | 2.119× | 1.999× | +6.02% |
| trmm | 1.610× | 1.586× | +1.49% | 1.585× | 1.851× | -14.40% |
| syrk | 1.522× | 1.463× | +4.03% | 1.385× | 1.361× | +1.76% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.414× | 1.402× | +0.83% |
| 3mm | 1.348× | 1.330× | +1.30% |
| atax | 0.842× | 0.947× | -11.11% |
| doitgen | 0.635× | 0.669× | -5.04% |
| gemm | 0.670× | 0.660× | +1.50% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.947×), doitgen (0.669×), gemm (0.660×) |
| Holdout | 0/15 | — | — | No direct measurement |
