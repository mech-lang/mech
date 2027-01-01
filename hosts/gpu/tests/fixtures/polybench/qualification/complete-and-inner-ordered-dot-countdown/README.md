# Complete-call and compiled-entry PolyBench timings

The optimization set selected branching directly on the updated count in ordered SIMD folds. The independent holdout ran after PR #1001 commit `df223343ab` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were cholesky, durbin. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `9903ef3e1dae285227be48889bd98ca6bc50d5a0`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.209× | 1.196× | +1.07% | -1.54% to +3.82% |
| Optimization | Compiled entry | 15/15 | 1.236× | 1.226× | +0.75% | -1.13% to +1.72% |
| Holdout | Complete call | 15/15 | 5.446× | 5.484× | -0.68% | -2.81% to +0.91% |
| Holdout | Compiled entry | 15/15 | 5.438× | 5.406× | +0.59% | -0.96% to +3.25% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 8/15 | correlation (0.992×), seidel-2d (0.990×), deriche (0.979×), atax (0.963×), nussinov (0.907×), gemm (0.839×), doitgen (0.759×), covariance (0.747×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 5/15 | deriche (0.988×), seidel-2d (0.987×), correlation (0.961×), nussinov (0.907×), doitgen (0.726×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.458× | 3.089× | +11.94% | 2.578× | 2.626× | -1.83% |
| 3mm | 2.317× | 2.227× | +4.03% | 1.861× | 1.828× | +1.81% |
| mvt | 2.089× | 1.982× | +5.41% | 1.473× | 1.473× | +0.00% |
| cholesky | 1.535× | 1.468× | +4.58% | 1.408× | 1.366× | +3.03% |
| 2mm | 1.352× | 1.352× | -0.03% | 2.295× | 2.397× | -4.27% |
| durbin | 1.216× | 1.216× | +0.00% | 1.371× | 1.242× | +10.41% |
| bicg | 1.057× | 1.114× | -5.12% | 1.133× | 1.119× | +1.29% |
| correlation | 0.944× | 0.992× | -4.78% | 0.957× | 0.961× | -0.49% |
| seidel-2d | 0.992× | 0.990× | +0.28% | 0.988× | 0.987× | +0.08% |
| deriche | 0.999× | 0.979× | +2.04% | 0.987× | 0.988× | -0.15% |
| atax | 0.914× | 0.963× | -5.11% | 1.065× | 1.001× | +6.42% |
| nussinov | 0.903× | 0.907× | -0.50% | 0.888× | 0.907× | -2.06% |
| gemm | 0.824× | 0.839× | -1.80% | 0.985× | 1.005× | -1.94% |
| doitgen | 0.789× | 0.759× | +3.96% | 0.719× | 0.726× | -0.95% |
| covariance | 0.766× | 0.747× | +2.52% | 1.080× | 1.070× | +0.87% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.650× | 22.650× | +0.00% | 23.377× | 23.258× | +0.51% |
| adi | 20.309× | 20.368× | -0.29% | 20.623× | 20.607× | +0.08% |
| ludcmp | 20.085× | 20.054× | +0.15% | 23.209× | 23.386× | -0.76% |
| jacobi-2d | 15.589× | 15.575× | +0.09% | 14.462× | 14.561× | -0.68% |
| jacobi-1d | 10.870× | 10.644× | +2.12% | 9.688× | 9.645× | +0.45% |
| heat-3d | 9.969× | 9.950× | +0.19% | 9.923× | 9.926× | -0.02% |
| floyd-warshall | 8.767× | 8.660× | +1.23% | 7.612× | 7.449× | +2.18% |
| fdtd-2d | 7.292× | 7.433× | -1.90% | 7.340× | 7.453× | -1.52% |
| gemver | 4.026× | 4.101× | -1.84% | 3.237× | 3.259× | -0.70% |
| gesummv | 1.944× | 2.042× | -4.78% | 2.404× | 2.404× | +0.00% |
| symm | 1.965× | 1.988× | -1.19% | 1.836× | 1.836× | +0.00% |
| trisolv | 1.681× | 1.768× | -4.92% | 2.040× | 2.021× | +0.97% |
| syr2k | 1.814× | 1.748× | +3.73% | 1.704× | 1.755× | -2.91% |
| trmm | 1.604× | 1.628× | -1.44% | 1.833× | 1.660× | +10.46% |
| syrk | 1.467× | 1.483× | -1.05% | 1.359× | 1.340× | +1.43% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.488× | 1.500× | -0.82% |
| 3mm | 1.262× | 1.262× | -0.03% |
| atax | 0.916× | 0.916× | +0.00% |
| doitgen | 0.655× | 0.648× | +1.07% |
| gemm | 0.645× | 0.630× | +2.38% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.916×), doitgen (0.648×), gemm (0.630×) |
| Holdout | 0/15 | — | — | No direct measurement |
