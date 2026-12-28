# Complete-call and compiled-entry PolyBench timings

The optimization set selected automatic inline output for an admitted row-tiled product graph. The fixed holdout ran after PR #1001 commit `59b39a0d00` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. 2mm is the only changed program in the optimization set. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. The report retains any baseline relinks with the pinned loaded code and data signatures. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The compiler uses ordinary owner storage for a vacant disjoint terminal F64 result. 2mm removes one physical 3,072-byte allocation and its free. The original arithmetic body is byte-identical and logical storage, output lifetime, and bounded behavior agree. Retain the compiler-selected inline backing for the terminal output of an admitted row-tiled product graph. Complete call moved from 1.188× to 0.964× C (+23.16%, 95% interval +19.14% to +28.44%). Compiled entry moved from 1.923× to 1.246× C (+54.36%, 95% interval +49.95% to +59.84%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15. The aggregate timing differences therefore occurred between byte-identical workers.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-inline-terminal-row-product-result/README.md)

Compiler commit `ce4d0c5eda5dbf7116d1221f65f3007aa3b05bc6`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.876× | 0.878× | -0.26% | -1.67% to +2.14% |
| Optimization | Compiled entry | 15/15 | 0.988× | 0.972× | +1.60% | -1.38% to +5.55% |
| Holdout | Complete call | 15/15 | 5.461× | 5.547× | -1.55% | -2.70% to -0.44% |
| Holdout | Compiled entry | 15/15 | 5.409× | 5.514× | -1.90% | -3.17% to -0.75% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 13/15 | deriche (0.994×), seidel-2d (0.992×), durbin (0.960×), cholesky (0.950×), nussinov (0.913×), correlation (0.901×), 2mm (0.901×), doitgen (0.890×), 3mm (0.880×), gemm (0.783×), atax (0.662×), covariance (0.650×), bicg (0.580×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 11/15 | deriche (0.992×), seidel-2d (0.988×), correlation (0.941×), gemm (0.937×), nussinov (0.898×), covariance (0.893×), cholesky (0.875×), atax (0.862×), doitgen (0.731×), mvt (0.727×), bicg (0.708×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.243× | 1.266× | -1.86% | 1.188× | 1.152× | +3.16% |
| mvt | 1.017× | 1.106× | -8.04% | 0.650× | 0.727× | -10.71% |
| deriche | 0.983× | 0.994× | -1.07% | 0.980× | 0.992× | -1.25% |
| seidel-2d | 0.990× | 0.992× | -0.18% | 0.987× | 0.988× | -0.04% |
| durbin | 0.934× | 0.960× | -2.77% | 1.048× | 1.032× | +1.54% |
| cholesky | 0.963× | 0.950× | +1.41% | 0.863× | 0.875× | -1.42% |
| nussinov | 0.899× | 0.913× | -1.49% | 0.877× | 0.898× | -2.39% |
| correlation | 0.914× | 0.901× | +1.41% | 0.926× | 0.941× | -1.59% |
| 2mm | 1.153× | 0.901× | +28.01% | 1.988× | 1.275× | +55.88% |
| doitgen | 0.779× | 0.890× | -12.42% | 0.759× | 0.731× | +3.78% |
| 3mm | 0.845× | 0.880× | -4.05% | 2.637× | 2.203× | +19.68% |
| gemm | 0.828× | 0.783× | +5.68% | 0.908× | 0.937× | -3.08% |
| atax | 0.651× | 0.662× | -1.73% | 0.827× | 0.862× | -3.98% |
| covariance | 0.638× | 0.650× | -1.92% | 0.916× | 0.893× | +2.63% |
| bicg | 0.580× | 0.580× | +0.00% | 0.556× | 0.708× | -21.52% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.662× | 22.830× | -0.74% | 23.490× | 23.461× | +0.13% |
| ludcmp | 20.805× | 20.917× | -0.54% | 23.617× | 23.276× | +1.47% |
| adi | 20.134× | 20.360× | -1.11% | 20.584× | 20.477× | +0.52% |
| jacobi-2d | 15.734× | 16.038× | -1.89% | 14.557× | 14.537× | +0.13% |
| jacobi-1d | 10.644× | 10.825× | -1.67% | 9.649× | 9.740× | -0.93% |
| heat-3d | 9.931× | 9.916× | +0.14% | 10.042× | 10.012× | +0.30% |
| floyd-warshall | 8.665× | 8.816× | -1.71% | 7.616× | 7.643× | -0.35% |
| fdtd-2d | 7.309× | 7.289× | +0.29% | 7.336× | 7.437× | -1.36% |
| gemver | 3.780× | 3.951× | -4.31% | 3.281× | 3.585× | -8.47% |
| trmm | 1.984× | 2.077× | -4.44% | 1.458× | 1.593× | -8.51% |
| gesummv | 2.014× | 1.958× | +2.83% | 2.282× | 2.415× | -5.48% |
| symm | 1.915× | 1.933× | -0.94% | 1.846× | 1.869× | -1.22% |
| syr2k | 1.775× | 1.819× | -2.44% | 1.740× | 1.781× | -2.31% |
| syrk | 1.545× | 1.650× | -6.40% | 1.608× | 1.600× | +0.49% |
| trisolv | 1.444× | 1.444× | -0.00% | 1.957× | 2.001× | -2.19% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.183× | 1.244× | -4.92% |
| 3mm | 1.034× | 1.026× | +0.84% |
| atax | 0.797× | 0.797× | +0.00% |
| doitgen | 0.635× | 0.662× | -4.17% |
| gemm | 0.621× | 0.650× | -4.55% |

For 2mm, the direct wrapper and arithmetic function have identical Object code bytes across the arms. The direct-output worker was relinked. Its matched interval is -10.49% to +6.15%, including a tie.

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 10/15 | 10/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.797×), doitgen (0.662×), gemm (0.650×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | deriche | 0.99362× | 0.975× to 1.009× |
| Complete call | seidel-2d | 0.99191× | 0.984× to 0.996× |
| Complete call | durbin | 0.96031× | 0.897× to 1.015× |
| Compiled entry | durbin | 1.03214× | 1.000× to 1.100× |
| Compiled entry | deriche | 0.99197× | 0.969× to 1.003× |
| Compiled entry | seidel-2d | 0.98775× | 0.985× to 0.994× |
