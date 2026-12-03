# Complete-call and compiled-entry PolyBench timings

The optimization set selected shared ordered prefixes across four cells in a proved private row recurrence. The fixed holdout ran after PR #1001 commit `e29d638af9` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were cholesky. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `82dda69d012c6d47775bcd54164bb0408c11b3f9`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.130× | 1.111× | +1.76% | -2.02% to +4.00% |
| Optimization | Compiled entry | 15/15 | 1.200× | 1.181× | +1.56% | -1.25% to +3.16% |
| Holdout | Complete call | 15/15 | 5.435× | 5.457× | -0.40% | -2.43% to +2.27% |
| Holdout | Compiled entry | 15/15 | 5.404× | 5.464× | -1.09% | -2.32% to +0.40% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 9/15 | seidel-2d (0.992×), deriche (0.991×), cholesky (0.963×), correlation (0.930×), atax (0.920×), nussinov (0.913×), gemm (0.851×), doitgen (0.764×), covariance (0.752×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 5/15 | 6/15 | deriche (0.999×), seidel-2d (0.987×), gemm (0.980×), cholesky (0.912×), nussinov (0.907×), doitgen (0.752×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.389× | 2.479× | -3.63% | 2.601× | 2.726× | -4.58% |
| mvt | 2.112× | 2.167× | -2.54% | 1.406× | 1.288× | +9.22% |
| 3mm | 1.497× | 1.409× | +6.23% | 1.784× | 1.825× | -2.28% |
| 2mm | 1.277× | 1.304× | -2.07% | 2.358× | 2.235× | +5.52% |
| durbin | 1.208× | 1.221× | -1.07% | 1.258× | 1.225× | +2.65% |
| bicg | 1.212× | 1.106× | +9.58% | 1.059× | 1.029× | +2.85% |
| seidel-2d | 0.991× | 0.992× | -0.18% | 0.988× | 0.987× | +0.10% |
| deriche | 0.985× | 0.991× | -0.57% | 1.009× | 0.999× | +0.96% |
| cholesky | 1.037× | 0.963× | +7.62% | 0.975× | 0.912× | +6.90% |
| correlation | 0.930× | 0.930× | -0.02% | 0.952× | 1.000× | -4.82% |
| atax | 0.933× | 0.920× | +1.41% | 1.138× | 1.035× | +10.00% |
| nussinov | 0.911× | 0.913× | -0.24% | 0.877× | 0.907× | -3.32% |
| gemm | 0.846× | 0.851× | -0.60% | 1.010× | 0.980× | +3.02% |
| doitgen | 0.842× | 0.764× | +10.30% | 0.773× | 0.752× | +2.75% |
| covariance | 0.778× | 0.752× | +3.48% | 1.042× | 1.085× | -3.90% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.401× | 22.325× | +0.34% | 23.402× | 23.533× | -0.56% |
| adi | 20.410× | 20.275× | +0.67% | 20.328× | 20.538× | -1.02% |
| ludcmp | 20.277× | 20.113× | +0.82% | 22.603× | 22.468× | +0.60% |
| jacobi-2d | 15.569× | 15.586× | -0.11% | 14.380× | 14.941× | -3.75% |
| jacobi-1d | 11.668× | 12.017× | -2.90% | 10.710× | 10.659× | +0.47% |
| heat-3d | 9.988× | 9.959× | +0.29% | 9.831× | 9.963× | -1.33% |
| floyd-warshall | 8.676× | 8.663× | +0.15% | 7.707× | 7.778× | -0.91% |
| fdtd-2d | 7.491× | 7.536× | -0.60% | 7.251× | 7.371× | -1.64% |
| gemver | 3.517× | 3.596× | -2.18% | 3.262× | 3.240× | +0.66% |
| symm | 1.975× | 2.194× | -9.95% | 1.719× | 1.742× | -1.29% |
| gesummv | 2.055× | 1.906× | +7.85% | 2.388× | 2.531× | -5.65% |
| syr2k | 1.858× | 1.813× | +2.49% | 1.738× | 1.760× | -1.24% |
| trisolv | 1.644× | 1.573× | +4.56% | 2.059× | 1.999× | +3.02% |
| trmm | 1.563× | 1.563× | -0.01% | 1.629× | 1.702× | -4.28% |
| syrk | 1.432× | 1.525× | -6.12% | 1.380× | 1.368× | +0.85% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.381× | 1.464× | -5.70% |
| 3mm | 1.336× | 1.362× | -1.88% |
| atax | 0.915× | 0.915× | +0.00% |
| doitgen | 0.671× | 0.657× | +2.15% |
| gemm | 0.653× | 0.649× | +0.75% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.915×), doitgen (0.657×), gemm (0.649×) |
| Holdout | 0/15 | — | — | No direct measurement |
