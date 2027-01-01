# Complete-call and compiled-entry PolyBench timings

The optimization set selected shared backing for independently owned terminal matrix-vector results. The fixed holdout ran after PR #1001 commit `71703435bd` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. BiCG is the only program with changed compiled Objects and linked executables. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

BiCG drops from four physical allocations and releases per call to one each. The two result owners retain their independent lifetimes and the same ordered arithmetic. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `edee237706327efb1be5ff679ea69a8e7e797e2a`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.061× | 1.064× | -0.33% | -2.57% to +2.98% |
| Optimization | Compiled entry | 15/15 | 1.100× | 1.055× | +4.25% | +2.09% to +5.99% |
| Holdout | Complete call | 15/15 | 5.592× | 5.603× | -0.18% | -1.65% to +0.92% |
| Holdout | Compiled entry | 15/15 | 5.579× | 5.585× | -0.11% | -1.19% to +1.26% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 10/15 | seidel-2d (0.995×), deriche (0.991×), cholesky (0.987×), correlation (0.970×), nussinov (0.928×), bicg (0.920×), atax (0.914×), gemm (0.831×), doitgen (0.779×), covariance (0.746×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 9/15 | atax (0.9999×), seidel-2d (0.990×), deriche (0.978×), gemm (0.946×), correlation (0.935×), nussinov (0.877×), cholesky (0.848×), bicg (0.754×), doitgen (0.719×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.018× | 2.167× | -6.88% | 1.588× | 1.642× | -3.33% |
| mvt | 1.536× | 1.660× | -7.51% | 1.206× | 1.047× | +15.16% |
| 2mm | 1.468× | 1.514× | -3.00% | 1.702× | 1.571× | +8.33% |
| 3mm | 1.093× | 1.149× | -4.87% | 1.761× | 1.761× | +0.00% |
| durbin | 1.145× | 1.145× | +0.00% | 1.350× | 1.283× | +5.21% |
| seidel-2d | 0.995× | 0.995× | +0.02% | 0.987× | 0.990× | -0.28% |
| deriche | 0.991× | 0.991× | -0.07% | 0.988× | 0.978× | +0.97% |
| cholesky | 0.987× | 0.987× | +0.00% | 0.835× | 0.848× | -1.45% |
| correlation | 0.897× | 0.970× | -7.48% | 0.935× | 0.935× | +0.00% |
| nussinov | 0.939× | 0.928× | +1.19% | 0.863× | 0.877× | -1.63% |
| bicg | 1.012× | 0.920× | +10.02% | 0.928× | 0.754× | +23.07% |
| atax | 0.951× | 0.914× | +4.05% | 1.067× | 0.9999× | +6.68% |
| gemm | 0.811× | 0.831× | -2.39% | 0.9999× | 0.946× | +5.73% |
| doitgen | 0.877× | 0.779× | +12.59% | 0.781× | 0.719× | +8.57% |
| covariance | 0.759× | 0.746× | +1.67% | 1.057× | 1.057× | +0.01% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.713× | 23.753× | -0.17% | 23.336× | 23.674× | -1.43% |
| ludcmp | 20.114× | 20.262× | -0.73% | 22.290× | 22.413× | -0.55% |
| adi | 20.294× | 20.172× | +0.61% | 20.222× | 20.472× | -1.22% |
| jacobi-2d | 15.659× | 15.881× | -1.40% | 14.479× | 14.636× | -1.07% |
| jacobi-1d | 10.858× | 10.542× | +3.00% | 10.492× | 10.941× | -4.11% |
| heat-3d | 9.889× | 9.937× | -0.48% | 9.943× | 9.860× | +0.84% |
| floyd-warshall | 8.675× | 8.722× | -0.54% | 7.696× | 7.653× | +0.55% |
| fdtd-2d | 7.420× | 7.402× | +0.25% | 7.390× | 7.301× | +1.23% |
| gemver | 4.147× | 3.928× | +5.58% | 3.774× | 3.643× | +3.60% |
| gesummv | 2.152× | 2.124× | +1.30% | 2.530× | 2.469× | +2.48% |
| trmm | 2.052× | 2.022× | +1.48% | 1.609× | 1.576× | +2.10% |
| symm | 1.900× | 1.900× | -0.01% | 1.837× | 1.889× | -2.77% |
| syr2k | 1.816× | 1.897× | -4.25% | 1.767× | 1.725× | +2.41% |
| trisolv | 1.501× | 1.711× | -12.31% | 2.218× | 2.262× | -1.92% |
| syrk | 1.648× | 1.551× | +6.30% | 1.578× | 1.602× | -1.46% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.487× | 1.550× | -4.03% |
| 3mm | 1.235× | 1.304× | -5.34% |
| atax | 0.881× | 0.881× | +0.05% |
| gemm | 0.623× | 0.681× | -8.63% |
| doitgen | 0.653× | 0.639× | +2.15% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.881×), gemm (0.681×), doitgen (0.639×) |
| Holdout | 0/15 | — | — | No direct measurement |
