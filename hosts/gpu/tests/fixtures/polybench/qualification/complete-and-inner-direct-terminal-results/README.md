# Complete-call and compiled-entry PolyBench timings

The optimization set selected direct publication of proved terminal shadow results. The fixed holdout ran after PR #1001 commit `3b50b31b7b` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Gram–Schmidt is the changed program in the optimization set. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. The full and prepared actors change only for Gram–Schmidt. All control actors match the previously published worker bytes. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The checked terminal writes the three fresh matrix descriptors to the final ABI result. The successful return path goes from 61 to 4 stack loads and from 32 to zero temporary stack stores. It publishes exactly one reference per result. All numerical machine bytes match. Retain direct publication after the optimization-only comparisons. Gram–Schmidt complete calls moved from 1.123× to 1.074× C (+4.52%, 95% interval +2.09% to +6.65%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-direct-terminal-results/README.md)

Compiler commit `c3a74c9d224cacb60ed9a7c8fe491d48977b5145`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.878× | 0.872× | +0.65% | -1.09% to +2.93% |
| Optimization | Compiled entry | 15/15 | 0.951× | 0.977× | -2.60% | -4.34% to +2.75% |
| Holdout | Complete call | 15/15 | 5.528× | 5.457× | +1.31% | -0.01% to +2.33% |
| Holdout | Compiled entry | 15/15 | 5.465× | 5.455× | +0.18% | -1.00% to +1.73% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 12/15 | mvt (<1.000×), seidel-2d (0.997×), durbin (0.973×), correlation (0.962×), nussinov (0.922×), 2mm (0.920×), 3mm (0.887×), gemm (0.812×), doitgen (0.765×), atax (0.691×), covariance (0.654×), bicg (0.542×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 9/15 | seidel-2d (0.989×), correlation (0.918×), cholesky (0.905×), nussinov (0.856×), atax (0.842×), covariance (0.842×), mvt (0.839×), doitgen (0.769×), bicg (0.581×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| cholesky | 1.065× | 1.089× | -2.20% | 0.937× | 0.905× | +3.49% |
| gramschmidt | 1.139× | 1.075× | +5.93% | 1.114× | 1.036× | +7.55% |
| deriche | 1.006× | 1.022× | -1.61% | 1.005× | 1.002× | +0.30% |
| mvt | 1.000× | 1.000× | +0.04% | 0.742× | 0.839× | -11.54% |
| seidel-2d | 1.014× | 0.997× | +1.74% | 0.987× | 0.989× | -0.18% |
| durbin | 0.973× | 0.973× | +0.00% | 1.064× | 1.048× | +1.53% |
| correlation | 0.919× | 0.962× | -4.45% | 0.942× | 0.918× | +2.63% |
| nussinov | 0.959× | 0.922× | +3.99% | 0.817× | 0.856× | -4.59% |
| 2mm | 0.912× | 0.920× | -0.92% | 1.316× | 1.304× | +0.93% |
| 3mm | 0.935× | 0.887× | +5.38% | 1.739× | 2.600× | -33.11% |
| gemm | 0.807× | 0.812× | -0.61% | 1.020× | 1.015× | +0.50% |
| doitgen | 0.795× | 0.765× | +3.91% | 0.741× | 0.769× | -3.64% |
| atax | 0.667× | 0.691× | -3.48% | 0.842× | 0.842× | +0.00% |
| covariance | 0.657× | 0.654× | +0.48% | 0.865× | 0.842× | +2.77% |
| bicg | 0.554× | 0.542× | +2.24% | 0.595× | 0.581× | +2.34% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.158× | 23.341× | -0.78% | 24.035× | 24.493× | -1.87% |
| ludcmp | 20.863× | 20.844× | +0.09% | 22.613× | 22.795× | -0.80% |
| adi | 20.360× | 20.506× | -0.71% | 20.250× | 20.217× | +0.16% |
| jacobi-2d | 15.664× | 15.706× | -0.27% | 14.335× | 14.356× | -0.15% |
| jacobi-1d | 11.640× | 11.838× | -1.67% | 10.047× | 10.095× | -0.48% |
| heat-3d | 10.033× | 9.924× | +1.10% | 9.858× | 10.099× | -2.38% |
| floyd-warshall | 8.698× | 8.654× | +0.51% | 7.682× | 7.671× | +0.14% |
| fdtd-2d | 7.435× | 7.276× | +2.19% | 7.619× | 7.585× | +0.45% |
| gemver | 3.930× | 3.683× | +6.71% | 3.653× | 3.583× | +1.96% |
| trmm | 1.923× | 1.962× | -1.95% | 1.523× | 1.470× | +3.59% |
| symm | 1.945× | 1.910× | +1.88% | 1.786× | 1.884× | -5.21% |
| syr2k | 1.783× | 1.792× | -0.53% | 1.672× | 1.722× | -2.91% |
| gesummv | 1.936× | 1.770× | +9.41% | 2.509× | 2.392× | +4.90% |
| syrk | 1.582× | 1.531× | +3.32% | 1.598× | 1.594× | +0.24% |
| trisolv | 1.472× | 1.458× | +0.96% | 1.901× | 1.800× | +5.57% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.256× | 1.268× | -0.99% |
| 3mm | 1.076× | 1.102× | -2.29% |
| atax | 0.845× | 0.897× | -5.77% |
| doitgen | 0.617× | 0.651× | -5.15% |
| gemm | 0.653× | 0.634× | +3.09% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 6/15 | 8/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.897×), doitgen (0.651×), gemm (0.634×) |
| Holdout | 0/15 | — | — | No direct measurement |
