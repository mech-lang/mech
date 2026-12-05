# Complete-call and compiled-entry PolyBench timings

The optimization set selected complete invocation teardown for an admitted terminal F64 output pair. The fixed holdout ran after PR #1001 commit `e4fab87f4f` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. BiCG and MVT are the changed programs in the optimization set. Across both sets, 28 programs keep byte-identical Objects and timing workers in the two compiler arms. The prepared executables are byte-identical in both arms. The report retains the verified baseline panic source locations. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The exported lifetime capability lets complete-call consumers reclaim the inline pair together after consuming both results. The executed cleanup replaces two explicit owner releases and two ordinary discard scans. The numerical instructions, physical allocations and logical bookkeeping before cleanup match. Retain the supported BiCG complete-call gain under the proved terminal output lifetime. BICG complete call moved from 0.611× to 0.535× C (+14.29%, 95% interval +7.79% to +24.04%). MVT complete call moved from 1.081× to 1.085× C (-0.35%, 95% interval -5.46% to +3.75%). The MVT effect is inconclusive. Prepared executables are byte-identical. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-terminal-pair-finalization-capability/README.md)

Compiler commit `2f018c38d0eb1c86c10f2ba22a115975dfb25365`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.949× | 0.935× | +1.51% | -1.51% to +8.99% |
| Optimization | Compiled entry | 15/15 | 1.008× | 1.010× | -0.21% | -3.60% to +2.92% |
| Holdout | Complete call | 15/15 | 5.304× | 5.337× | -0.62% | -2.48% to +2.79% |
| Holdout | Compiled entry | 15/15 | 5.424× | 5.478× | -0.99% | -3.32% to +1.41% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 11/15 | 11/15 | seidel-2d (0.994×), deriche (0.994×), cholesky (0.977×), nussinov (0.942×), durbin (0.923×), correlation (0.914×), 2mm (0.902×), gemm (0.796×), atax (0.667×), covariance (0.649×), bicg (0.511×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | gemm (<1.000×), deriche (0.986×), correlation (0.955×), cholesky (0.952×), nussinov (0.892×), covariance (0.880×), atax (0.879×), mvt (0.871×), doitgen (0.792×), bicg (0.708×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 3mm | 1.861× | 1.959× | -5.01% | 2.544× | 2.341× | +8.68% |
| gramschmidt | 1.129× | 1.218× | -7.23% | 1.089× | 1.095× | -0.55% |
| mvt | 1.193× | 1.192× | +0.08% | 0.887× | 0.871× | +1.87% |
| doitgen | 1.174× | 1.048× | +12.00% | 0.750× | 0.792× | -5.26% |
| seidel-2d | 0.995× | 0.994× | +0.16% | 0.990× | 1.014× | -2.42% |
| deriche | 0.989× | 0.994× | -0.51% | 0.993× | 0.986× | +0.67% |
| cholesky | 0.967× | 0.977× | -1.02% | 0.923× | 0.952× | -3.03% |
| nussinov | 0.953× | 0.942× | +1.11% | 0.897× | 0.892× | +0.56% |
| durbin | 0.936× | 0.923× | +1.40% | 1.048× | 1.048× | +0.00% |
| correlation | 0.914× | 0.914× | +0.01% | 0.980× | 0.955× | +2.60% |
| 2mm | 0.920× | 0.902× | +2.00% | 1.481× | 1.405× | +5.43% |
| gemm | 0.811× | 0.796× | +1.84% | 1.074× | 1.000× | +7.43% |
| atax | 0.667× | 0.667× | +0.00% | 0.828× | 0.879× | -5.88% |
| covariance | 0.633× | 0.649× | -2.42% | 0.884× | 0.880× | +0.53% |
| bicg | 0.633× | 0.511× | +23.72% | 0.625× | 0.708× | -11.76% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.351× | 23.018× | -2.90% | 23.327× | 23.583× | -1.09% |
| adi | 20.397× | 20.503× | -0.51% | 20.457× | 20.553× | -0.46% |
| ludcmp | 19.903× | 19.938× | -0.17% | 23.052× | 23.269× | -0.93% |
| jacobi-2d | 15.704× | 15.608× | +0.62% | 14.223× | 14.376× | -1.06% |
| jacobi-1d | 10.962× | 10.691× | +2.53% | 9.937× | 10.162× | -2.22% |
| heat-3d | 9.935× | 9.914× | +0.20% | 10.005× | 9.892× | +1.14% |
| floyd-warshall | 8.703× | 8.746× | -0.49% | 7.598× | 7.656× | -0.76% |
| fdtd-2d | 7.215× | 7.276× | -0.85% | 7.413× | 7.193× | +3.05% |
| gemver | 4.048× | 4.036× | +0.30% | 3.456× | 3.293× | +4.95% |
| gesummv | 1.986× | 2.095× | -5.19% | 2.226× | 2.378× | -6.36% |
| symm | 1.893× | 2.036× | -7.01% | 1.816× | 1.868× | -2.77% |
| trmm | 1.852× | 1.807× | +2.47% | 1.555× | 1.665× | -6.59% |
| syr2k | 1.800× | 1.759× | +2.31% | 1.743× | 1.755× | -0.71% |
| syrk | 1.451× | 1.482× | -2.09% | 1.621× | 1.645× | -1.43% |
| trisolv | 1.031× | 1.011× | +2.00% | 1.922× | 1.902× | +1.06% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.170× | 1.244× | -5.91% |
| 3mm | 1.000× | 1.008× | -0.83% |
| atax | 0.820× | 0.852× | -3.79% |
| doitgen | 0.649× | 0.690× | -5.95% |
| gemm | 0.663× | 0.654× | +1.49% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 8/15 | 8/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 4/5 | 3/5 | atax (0.852×), doitgen (0.690×), gemm (0.654×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | doitgen | 1.04786× | 0.831× to 1.268× |
| Complete call | seidel-2d | 0.99386× | 0.977× to 0.997× |
| Complete call | deriche | 0.99355× | 0.977× to 1.031× |
| Complete call | cholesky | 0.97664× | 0.936× to 1.046× |
| Compiled entry | durbin | 1.04765× | 1.000× to 1.138× |
| Compiled entry | seidel-2d | 1.01404× | 0.998× to 1.037× |
| Compiled entry | gemm | 0.99996× | 0.948× to 1.030× |
| Compiled entry | deriche | 0.98611× | 0.964× to 1.004× |
| Compiled entry | correlation | 0.95530× | 0.935× to 0.990× |
| Compiled entry | cholesky | 0.95154× | 0.882× to 1.053× |

## Relink crossover and host repair

The assembled run placed 3mm and Doitgen above C in both compiler arms. A balanced crossover separately timed the published worker and the relinked worker against the same fresh strict C controls. The cross-version audit found identical loaded instructions and Rust panic source location differences. The matched crossover establishes a difference between these executables without assigning its cause to their arithmetic.

| Program | Published worker / C | Relinked worker / C | Speedup | Paired 95% interval |
|---|---:|---:|---:|---:|
| 3mm | 0.881× | 1.815× | -51.49% | -55.31% to -29.25% |
| doitgen | 0.785× | 1.238× | -36.61% | -55.56% to -14.96% |

A follow-up host edit retains the original source locations for ordinary cleanup and restores the published worker bytes in both cases. This report preserves the original frozen measurements and the separate crossover.
