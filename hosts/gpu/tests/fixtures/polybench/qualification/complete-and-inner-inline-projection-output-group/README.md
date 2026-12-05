# Complete-call and compiled-entry PolyBench timings

The optimization set selected automatic backing for a private group of three F64 results. The fixed holdout ran after PR #1001 commit `4108f9f54a` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Gram–Schmidt is the only changed program in the optimization set. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. The report retains any baseline relinks with the pinned loaded code signatures and the verified panic source metadata differences. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The compact runtime selects a 32 KiB uninitialized owner-storage tier from the Object import. Gram–Schmidt removes one 16,960-byte allocation and its free while retaining independently released outputs. Both forms retain the same arithmetic bytes and logical allocation counts. The legacy baseline relinks differ only in four Rust panic source line numbers per executable. Retain the compiler-selected inline backing for a vacant private group of independent F64 outputs. Complete call moved from 1.195× to 1.138× C (+5.02%, 95% interval +2.11% to +7.19%). Compiled entry moved from 1.140× to 1.051× C (+8.43%, 95% interval +5.60% to +12.32%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-inline-projection-output-group/README.md)

Compiler commit `6e17cf9e079b2973705abf323a2ea96329eff20f`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.873× | 0.860× | +1.53% | -1.79% to +4.83% |
| Optimization | Compiled entry | 15/15 | 0.937× | 0.964× | -2.80% | -5.88% to +3.49% |
| Holdout | Complete call | 15/15 | 5.382× | 5.347× | +0.64% | -1.37% to +2.20% |
| Holdout | Compiled entry | 15/15 | 5.359× | 5.335× | +0.44% | -1.21% to +2.45% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 11/15 | 13/15 | seidel-2d (0.992×), 2mm (0.990×), deriche (0.989×), cholesky (0.960×), durbin (0.922×), nussinov (0.913×), correlation (0.896×), 3mm (0.870×), gemm (0.789×), doitgen (0.728×), covariance (0.620×), atax (0.619×), bicg (0.574×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 11/15 | seidel-2d (0.987×), deriche (0.984×), gemm (0.975×), cholesky (0.915×), covariance (0.902×), correlation (0.894×), mvt (0.853×), nussinov (0.842×), atax (0.787×), doitgen (0.740×), bicg (0.630×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.279× | 1.195× | +6.95% | 1.106× | 1.029× | +7.45% |
| mvt | 1.073× | 1.128× | -4.88% | 0.819× | 0.853× | -3.92% |
| seidel-2d | 0.991× | 0.992× | -0.14% | 0.978× | 0.987× | -0.96% |
| 2mm | 1.000× | 0.990× | +0.99% | 1.159× | 1.147× | +1.05% |
| deriche | 0.997× | 0.989× | +0.80% | 0.972× | 0.984× | -1.20% |
| cholesky | 1.030× | 0.960× | +7.33% | 0.908× | 0.915× | -0.73% |
| durbin | 0.883× | 0.922× | -4.16% | 1.048× | 1.064× | -1.50% |
| nussinov | 0.926× | 0.913× | +1.43% | 0.887× | 0.842× | +5.42% |
| correlation | 0.909× | 0.896× | +1.46% | 0.879× | 0.894× | -1.65% |
| 3mm | 0.899× | 0.870× | +3.40% | 1.772× | 2.509× | -29.38% |
| gemm | 0.779× | 0.789× | -1.24% | 0.980× | 0.975× | +0.51% |
| doitgen | 0.757× | 0.728× | +4.04% | 0.699× | 0.740× | -5.56% |
| covariance | 0.614× | 0.620× | -0.99% | 0.949× | 0.902× | +5.17% |
| atax | 0.691× | 0.619× | +11.54% | 0.754× | 0.787× | -4.20% |
| bicg | 0.561× | 0.574× | -2.19% | 0.589× | 0.630× | -6.52% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.854× | 22.832× | +0.10% | 23.876× | 23.698× | +0.75% |
| ludcmp | 20.890× | 20.833× | +0.28% | 23.018× | 23.255× | -1.02% |
| adi | 20.857× | 20.790× | +0.32% | 20.416× | 20.531× | -0.56% |
| jacobi-2d | 15.446× | 15.516× | -0.45% | 14.193× | 14.255× | -0.44% |
| jacobi-1d | 11.341× | 11.342× | -0.01% | 9.689× | 9.508× | +1.91% |
| heat-3d | 9.888× | 9.858× | +0.30% | 10.040× | 9.943× | +0.98% |
| floyd-warshall | 8.686× | 8.760× | -0.84% | 7.725× | 7.693× | +0.41% |
| fdtd-2d | 7.461× | 7.521× | -0.81% | 7.321× | 7.206× | +1.59% |
| gemver | 3.834× | 3.703× | +3.54% | 3.021× | 3.149× | -4.06% |
| trmm | 1.939× | 1.954× | -0.77% | 1.680× | 1.555× | +7.99% |
| symm | 1.881× | 1.905× | -1.25% | 1.806× | 1.806× | -0.01% |
| syr2k | 1.766× | 1.838× | -3.90% | 1.687× | 1.724× | -2.19% |
| gesummv | 1.667× | 1.726× | -3.44% | 2.204× | 2.222× | -0.82% |
| syrk | 1.523× | 1.555× | -2.01% | 1.580× | 1.541× | +2.55% |
| trisolv | 1.313× | 1.088× | +20.66% | 1.829× | 1.828× | +0.06% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.210× | 1.234× | -1.99% |
| 3mm | 1.026× | 1.052× | -2.48% |
| atax | 0.914× | 0.879× | +3.95% |
| doitgen | 0.653× | 0.660× | -1.09% |
| gemm | 0.650× | 0.655× | -0.74% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 9/15 | 10/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.879×), doitgen (0.660×), gemm (0.655×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | seidel-2d | 0.99190× | 0.973× to 1.011× |
| Complete call | 2mm | 0.99040× | 0.909× to 1.074× |
| Complete call | deriche | 0.98926× | 0.976× to 1.011× |
| Complete call | cholesky | 0.95987× | 0.915× to 1.014× |
| Compiled entry | gramschmidt | 1.02927× | 0.994× to 1.084× |
| Compiled entry | seidel-2d | 0.98714× | 0.966× to 1.011× |
| Compiled entry | deriche | 0.98386× | 0.975× to 0.996× |
| Compiled entry | gemm | 0.97472× | 0.937× to 1.010× |
