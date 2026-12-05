# Complete-call and compiled-entry PolyBench timings

The optimization set selected a borrowed F64 entry for the separately emitted shared-product plan. The fixed holdout ran after PR #1001 commit `1b2ddc52bb` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. MVT is the changed program in the optimization set. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. All baseline executables match the previously published workers. The MVT compiled entry uses the same borrowed-input ABI as the complete call. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

MVT builds a 20-word packet in place of 30 words. The reached entry executes 94 instructions in place of 200 before reserving its two output views. Full shape checks and ordinary replay remain available. The two clocks invoke the same selected entry. Keep the borrowed-input entry on the separate shared-product proof. Complete call moved from 1.029× to 0.958× C (+7.32%, 95% interval +2.58% to +11.85%). Compiled entry moved from 0.891× to 0.850× C (+4.84%, 95% interval +1.57% to +9.33%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-borrowed-f64-inputs/README.md)

Compiler commit `a4ea16f934d4e83c8bde1fc521352af030724134`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.869× | 0.873× | -0.42% | -2.41% to +2.84% |
| Optimization | Compiled entry | 15/15 | 0.991× | 0.967× | +2.45% | -1.57% to +5.63% |
| Holdout | Complete call | 15/15 | 5.576× | 5.584× | -0.14% | -1.69% to +0.90% |
| Holdout | Compiled entry | 15/15 | 5.436× | 5.413× | +0.42% | -1.45% to +1.35% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 13/15 | seidel-2d (0.992×), deriche (0.988×), correlation (0.987×), cholesky (0.976×), durbin (0.936×), 2mm (0.908×), nussinov (0.897×), 3mm (0.886×), gemm (0.847×), doitgen (0.761×), atax (0.675×), covariance (0.673×), bicg (0.530×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 11/15 | deriche (0.999×), seidel-2d (0.993×), correlation (0.975×), gemm (0.960×), cholesky (0.917×), nussinov (0.865×), covariance (0.865×), atax (0.845×), mvt (0.808×), doitgen (0.736×), bicg (0.589×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.171× | 1.248× | -6.18% | 1.059× | 1.077× | -1.65% |
| mvt | 1.018× | 1.054× | -3.46% | 0.947× | 0.808× | +17.31% |
| seidel-2d | 0.980× | 0.992× | -1.18% | 0.989× | 0.993× | -0.42% |
| deriche | 1.000× | 0.988× | +1.23% | 0.996× | 0.999× | -0.29% |
| correlation | 0.938× | 0.987× | -4.93% | 0.951× | 0.975× | -2.52% |
| cholesky | 0.966× | 0.976× | -1.04% | 0.924× | 0.917× | +0.69% |
| durbin | 0.974× | 0.936× | +4.08% | 1.081× | 1.032× | +4.69% |
| 2mm | 0.963× | 0.908× | +6.09% | 1.244× | 1.256× | -0.98% |
| nussinov | 0.837× | 0.897× | -6.69% | 0.948× | 0.865× | +9.63% |
| 3mm | 0.910× | 0.886× | +2.69% | 2.483× | 2.293× | +8.26% |
| gemm | 0.808× | 0.847× | -4.67% | 1.015× | 0.960× | +5.70% |
| doitgen | 0.791× | 0.761× | +4.03% | 0.736× | 0.736× | +0.00% |
| atax | 0.712× | 0.675× | +5.56% | 0.845× | 0.845× | +0.00% |
| covariance | 0.670× | 0.673× | -0.51% | 0.851× | 0.865× | -1.62% |
| bicg | 0.530× | 0.530× | +0.00% | 0.589× | 0.589× | -0.06% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.968× | 23.004× | -0.16% | 23.435× | 23.403× | +0.14% |
| adi | 20.799× | 20.822× | -0.11% | 20.523× | 20.519× | +0.02% |
| ludcmp | 20.465× | 20.624× | -0.77% | 23.415× | 23.708× | -1.24% |
| jacobi-2d | 15.796× | 15.810× | -0.09% | 14.393× | 14.429× | -0.25% |
| jacobi-1d | 11.740× | 11.591× | +1.28% | 9.694× | 9.512× | +1.92% |
| heat-3d | 10.005× | 10.073× | -0.68% | 9.918× | 9.954× | -0.36% |
| floyd-warshall | 8.717× | 8.764× | -0.54% | 7.581× | 7.646× | -0.85% |
| fdtd-2d | 7.374× | 7.305× | +0.93% | 7.362× | 7.371× | -0.12% |
| gemver | 4.012× | 3.870× | +3.66% | 3.679× | 3.619× | +1.65% |
| trmm | 2.054× | 2.023× | +1.51% | 1.537× | 1.516× | +1.34% |
| gesummv | 1.892× | 1.945× | -2.73% | 2.457× | 2.395× | +2.59% |
| symm | 1.964× | 1.916× | +2.53% | 1.754× | 1.811× | -3.16% |
| syr2k | 1.831× | 1.790× | +2.31% | 1.767× | 1.764× | +0.18% |
| trisolv | 1.500× | 1.652× | -9.18% | 1.761× | 1.741× | +1.16% |
| syrk | 1.596× | 1.588× | +0.50% | 1.621× | 1.566× | +3.49% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.190× | 1.143× | +4.15% |
| 3mm | 1.061× | 1.062× | -0.02% |
| atax | 0.910× | 0.875× | +4.06% |
| doitgen | 0.624× | 0.631× | -1.07% |
| gemm | 0.635× | 0.630× | +0.75% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 8/15 | 10/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.875×), doitgen (0.631×), gemm (0.630×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | seidel-2d | 0.99190× | 0.989× to 0.995× |
| Complete call | deriche | 0.98784× | 0.951× to 1.008× |
| Complete call | correlation | 0.98672× | 0.944× to 1.018× |
| Complete call | cholesky | 0.97633× | 0.926× to 1.020× |
| Compiled entry | durbin | 1.03232× | 1.016× to 1.129× |
| Compiled entry | deriche | 0.99929× | 0.975× to 1.008× |
| Compiled entry | seidel-2d | 0.99289× | 0.988× to 1.014× |
| Compiled entry | correlation | 0.97538× | 0.912× to 1.000× |
| Compiled entry | gemm | 0.96025× | 0.880× to 0.995× |
