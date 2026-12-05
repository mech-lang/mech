# Complete-call and compiled-entry PolyBench timings

The optimization set selected a compact borrowed entry and separate replay. The fixed holdout ran after PR #1001 commit `790797cef1` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Gram–Schmidt is the changed program in the optimization set. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. The full and prepared actors change only for Gram–Schmidt. All control actors match the previously published worker bytes. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The compact entry binds the proved borrowed views without building the checked source frame. Its frame is 352 bytes, down from 30,576 bytes. Stack loads and stores before the numerical phase go from 158 to 22. The exact numerical machine bytes match. Retain the compact entry after the optimization-only comparisons. Gram–Schmidt's compiled entry moved from 1.024× to 0.960× C (+6.62%, 95% interval +3.94% to +9.42%). The complete-call estimate moved from 1.068× to 1.031× C (+3.56%, with the interval touching zero). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-compact-shadow-entry/README.md)

Compiler commit `9af9be6b9da8d54ed44a0ed70b0483341d8f1c22`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.859× | 0.875× | -1.80% | -3.21% to +0.78% |
| Optimization | Compiled entry | 15/15 | 0.947× | 0.946× | +0.14% | -2.81% to +3.03% |
| Holdout | Complete call | 15/15 | 5.554× | 5.510× | +0.80% | -0.66% to +1.92% |
| Holdout | Compiled entry | 15/15 | 5.528× | 5.455× | +1.33% | -1.16% to +3.38% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 12/15 | mvt (0.999×), seidel-2d (0.989×), nussinov (0.972×), cholesky (0.966×), correlation (0.957×), 2mm (0.955×), 3mm (0.950×), doitgen (0.825×), gemm (0.808×), atax (0.662×), covariance (0.632×), bicg (0.506×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 12/15 | seidel-2d (0.986×), deriche (0.983×), gramschmidt (0.970×), gemm (0.926×), correlation (0.926×), cholesky (0.898×), atax (0.878×), nussinov (0.866×), covariance (0.864×), mvt (0.845×), doitgen (0.740×), bicg (0.629×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.102× | 1.114× | -1.07% | 1.065× | 0.970× | +9.82% |
| durbin | 1.000× | 1.052× | -4.95% | 1.033× | 1.032× | +0.04% |
| deriche | 1.004× | 1.006× | -0.21% | 0.980× | 0.983× | -0.30% |
| mvt | 0.910× | 0.999× | -8.88% | 0.794× | 0.845× | -6.07% |
| seidel-2d | 0.991× | 0.989× | +0.22% | 0.988× | 0.986× | +0.24% |
| nussinov | 0.919× | 0.972× | -5.45% | 0.861× | 0.866× | -0.53% |
| cholesky | 0.973× | 0.966× | +0.70% | 0.908× | 0.898× | +1.06% |
| correlation | 0.957× | 0.957× | +0.01% | 0.941× | 0.926× | +1.59% |
| 2mm | 0.910× | 0.955× | -4.71% | 1.268× | 1.231× | +2.97% |
| 3mm | 0.912× | 0.950× | -3.96% | 1.712× | 1.822× | -6.04% |
| doitgen | 0.783× | 0.825× | -5.11% | 0.726× | 0.740× | -1.84% |
| gemm | 0.838× | 0.808× | +3.72% | 0.946× | 0.926× | +2.11% |
| atax | 0.700× | 0.662× | +5.71% | 0.895× | 0.878× | +1.97% |
| covariance | 0.620× | 0.632× | -1.96% | 0.887× | 0.864× | +2.71% |
| bicg | 0.506× | 0.506× | +0.05% | 0.600× | 0.629× | -4.53% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.346× | 22.957× | +1.69% | 24.233× | 24.237× | -0.02% |
| ludcmp | 20.751× | 20.876× | -0.60% | 23.383× | 23.442× | -0.25% |
| adi | 20.490× | 20.286× | +1.01% | 20.233× | 20.284× | -0.25% |
| jacobi-2d | 15.917× | 15.693× | +1.43% | 14.617× | 14.398× | +1.53% |
| jacobi-1d | 11.890× | 11.940× | -0.42% | 9.729× | 9.683× | +0.47% |
| heat-3d | 10.060× | 9.893× | +1.68% | 10.041× | 9.948× | +0.93% |
| floyd-warshall | 8.645× | 8.757× | -1.28% | 7.655× | 7.645× | +0.13% |
| fdtd-2d | 7.447× | 7.572× | -1.65% | 7.239× | 7.245× | -0.08% |
| gemver | 4.099× | 3.986× | +2.84% | 3.359× | 3.348× | +0.33% |
| trmm | 2.038× | 2.054× | -0.76% | 1.654× | 1.667× | -0.78% |
| symm | 1.929× | 1.929× | -0.01% | 1.785× | 1.774× | +0.64% |
| gesummv | 1.864× | 1.877× | -0.73% | 2.582× | 2.499× | +3.32% |
| syr2k | 1.801× | 1.823× | -1.22% | 1.721× | 1.749× | -1.61% |
| syrk | 1.570× | 1.492× | +5.20% | 1.612× | 1.558× | +3.47% |
| trisolv | 1.429× | 1.360× | +5.09% | 2.133× | 1.889× | +12.93% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.195× | 1.219× | -1.99% |
| 3mm | 1.050× | 1.025× | +2.44% |
| atax | 0.900× | 0.834× | +7.97% |
| gemm | 0.650× | 0.655× | -0.77% |
| doitgen | 0.660× | 0.653× | +1.05% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 10/15 | 10/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.834×), gemm (0.655×), doitgen (0.653×) |
| Holdout | 0/15 | — | — | No direct measurement |
