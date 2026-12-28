# Complete-call and compiled-entry PolyBench timings

The optimization set selected direct owner return from terminal F64 pair reservations. The fixed holdout ran after PR #1001 commit `cc6a206afa` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed compiled programs are bicg, mvt. The other 28 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The shared terminal pair removes the separate workspace query, the four-word temporary allocator packet and two publication retains. Both output spans remain independently registered and are fully written before publication. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `40d26c5ca4c976b3cb1c3bdc0183902736eba104`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.971× | 0.966× | +0.44% | -1.72% to +3.46% |
| Optimization | Compiled entry | 15/15 | 1.008× | 0.987× | +2.04% | +0.33% to +3.99% |
| Holdout | Complete call | 15/15 | 5.490× | 5.559× | -1.23% | -2.56% to +0.55% |
| Holdout | Compiled entry | 15/15 | 5.523× | 5.540× | -0.30% | -1.21% to +1.16% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

The component evaluation also measured the exact previously published workers in fresh matched comparisons. [Component measurements](../component-terminal-owner-return/README.md)

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.996×), deriche (0.981×), nussinov (0.967×), cholesky (0.957×), correlation (0.877×), atax (0.875×), doitgen (0.849×), gemm (0.803×), covariance (0.642×), bicg (0.609×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | seidel-2d (0.985×), deriche (0.980×), covariance (0.921×), gemm (0.916×), correlation (0.907×), cholesky (0.896×), nussinov (0.847×), mvt (0.844×), doitgen (0.722×), bicg (0.652×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 2mm | 1.474× | 1.431× | +3.01% | 1.691× | 1.619× | +4.39% |
| mvt | 1.463× | 1.388× | +5.38% | 0.969× | 0.844× | +14.84% |
| gramschmidt | 1.361× | 1.355× | +0.45% | 1.293× | 1.293× | +0.00% |
| durbin | 1.169× | 1.194× | -2.11% | 1.307× | 1.339× | -2.40% |
| 3mm | 1.011× | 1.011× | +0.00% | 1.281× | 1.240× | +3.33% |
| seidel-2d | 0.995× | 0.996× | -0.02% | 0.986× | 0.985× | +0.06% |
| deriche | 0.987× | 0.981× | +0.58% | 0.980× | 0.980× | +0.00% |
| nussinov | 0.884× | 0.967× | -8.53% | 0.814× | 0.847× | -3.91% |
| cholesky | 0.947× | 0.957× | -1.05% | 0.896× | 0.896× | +0.00% |
| correlation | 0.897× | 0.877× | +2.37% | 0.922× | 0.907× | +1.61% |
| atax | 0.852× | 0.875× | -2.59% | 1.050× | 1.067× | -1.56% |
| doitgen | 0.765× | 0.849× | -9.92% | 0.729× | 0.722× | +0.95% |
| gemm | 0.798× | 0.803× | -0.62% | 0.965× | 0.916× | +5.43% |
| covariance | 0.632× | 0.642× | -1.46% | 0.907× | 0.921× | -1.53% |
| bicg | 0.761× | 0.609× | +25.03% | 0.725× | 0.652× | +11.15% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.980× | 22.814× | +0.73% | 24.210× | 23.823× | +1.63% |
| adi | 20.386× | 20.432× | -0.22% | 20.698× | 20.340× | +1.76% |
| ludcmp | 20.386× | 20.226× | +0.79% | 22.912× | 23.234× | -1.38% |
| jacobi-2d | 15.642× | 15.694× | -0.33% | 14.279× | 14.536× | -1.77% |
| jacobi-1d | 11.793× | 11.691× | +0.87% | 10.096× | 9.953× | +1.44% |
| heat-3d | 9.957× | 9.964× | -0.07% | 9.953× | 9.930× | +0.24% |
| floyd-warshall | 8.684× | 8.793× | -1.23% | 7.650× | 7.775× | -1.61% |
| fdtd-2d | 7.297× | 7.327× | -0.41% | 7.280× | 7.352× | -0.98% |
| gemver | 3.762× | 3.703× | +1.61% | 3.589× | 3.624× | -0.97% |
| gesummv | 1.864× | 2.013× | -7.42% | 2.334× | 2.569× | -9.14% |
| symm | 1.922× | 2.000× | -3.91% | 1.795× | 1.778× | +0.96% |
| trmm | 1.954× | 1.977× | -1.19% | 1.627× | 1.513× | +7.50% |
| syr2k | 1.775× | 1.787× | -0.71% | 1.733× | 1.727× | +0.36% |
| trisolv | 1.628× | 1.686× | -3.42% | 2.199× | 2.266× | -2.96% |
| syrk | 1.469× | 1.516× | -3.12% | 1.585× | 1.566× | +1.24% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.524× | 1.476× | +3.31% |
| 3mm | 1.108× | 1.100× | +0.73% |
| atax | 0.845× | 0.845× | +0.00% |
| doitgen | 0.648× | 0.635× | +2.14% |
| gemm | 0.650× | 0.630× | +3.16% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.845×), doitgen (0.635×), gemm (0.630×) |
| Holdout | 0/15 | — | — | No direct measurement |
