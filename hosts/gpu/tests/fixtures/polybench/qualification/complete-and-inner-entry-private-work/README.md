# Complete-call and compiled-entry PolyBench timings

The optimization set selected heap-free placement of final matrices in the complete call. The fixed holdout ran after PR #1001 commit `d4d320fe6b` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. Both compiler arms use the same host source and frozen C controls. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The compiler lays out all three final matrices as a fixed, typed payload. The heap-independent entry returns that payload directly using the proved output order and extents. It writes no runtime view descriptors and has no result owner to reserve or release. The complete-call worker acquires the destination after starting the clock. Argument, geometry and overlap checks precede writes, and ordinary compact execution handles refusals. gramschmidt complete calls moved from 0.996× to 0.939× C (+6.06%, 95% matched interval +3.27% to +7.63%, 95% Mech/C interval 0.921× to 0.956×). Compiled entry moved from 0.940× to 0.941× C (-0.15%, 95% matched interval -2.41% to +2.59%, 95% Mech/C interval 0.927× to 0.961×). deriche complete calls moved from 0.978× to 0.972× C (+0.70%, 95% matched interval -0.20% to +1.54%, 95% Mech/C interval 0.965× to 0.978×). Compiled entry moved from 0.981× to 0.975× C (+0.62%, 95% matched interval -0.74% to +1.53%, 95% Mech/C interval 0.969× to 0.982×). Both compiler arms were linked with the current host. The baseline retains the original Objects for every source and decoded program. The unchanged programs have the same linked workers in the matched arms. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Deriche and Gram–Schmidt matched comparisons](../component-complete-call-parity/README.md)

## Complete-call parity

Deriche skips two redundant scratch clears after the compiler proves complete overwrite. Gram–Schmidt writes its three final matrices directly into a statically laid out destination. The complete-call timer covers preparing that destination. The strict C control receives its caller-owned live-out arrays. The separate compiled-entry clock uses the prepared compact ABI.

Both benchmarks have pooled complete-call intervals below 1.0× C. A preliminary full sweep interrupted by background Git packing and insufficient disk space is excluded from the three completed sweeps.

See the [fixed-result placement qualification and matched comparisons](../component-complete-call-parity/projection-fixed-result-layout/README.md).

## Three matched optimization sweeps

The pooled estimate is the geometric mean of each sweep’s ratio of medians. Each sweep uses 24 fresh triples with an independent balanced schedule. Both compiler arms and the C controls are identical across the three sweeps. The holdout is scored independently after the freeze.

| Boundary | Old Mech/C | New Mech/C | Speedup | Old parity wins | New parity wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.8287× | 0.8234× | +0.64% | 14/15 | 15/15 |
| Compiled entry | 0.8688× | 0.8667× | +0.24% | 12/15 | 12/15 |

| Benchmark | Previous complete / C | New complete / C | Speedup | Previous entry / C | New entry / C | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| seidel-2d | 0.9934× | 0.9944× | -0.10% | 0.9893× | 0.9881× | +0.12% |
| mvt | 1.0057× | 0.9878× | +1.81% | 0.7651× | 0.7492× | +2.12% |
| cholesky | 0.9774× | 0.9852× | -0.80% | 0.8890× | 0.8856× | +0.38% |
| deriche | 0.9848× | 0.9772× | +0.78% | 0.9807× | 0.9778× | +0.30% |
| gramschmidt | 1.0000× | 0.9721× | +2.86% | 0.9468× | 0.9331× | +1.46% |
| durbin | 0.9106× | 0.9242× | -1.48% | 1.0483× | 1.0439× | +0.43% |
| nussinov | 0.9445× | 0.9098× | +3.82% | 0.8755× | 0.8693× | +0.72% |
| correlation | 0.8953× | 0.8956× | -0.03% | 0.9498× | 0.9399× | +1.06% |
| doitgen | 0.8081× | 0.7944× | +1.73% | 0.7359× | 0.7269× | +1.23% |
| 2mm | 0.8072× | 0.7920× | +1.92% | 1.0376× | 1.0120× | +2.53% |
| 3mm | 0.7622× | 0.7541× | +1.07% | 1.0110× | 1.0312× | -1.96% |
| gemm | 0.6912× | 0.6962× | -0.72% | 0.5961× | 0.6295× | -5.31% |
| atax | 0.6777× | 0.6943× | -2.40% | 0.8409× | 0.8404× | +0.06% |
| covariance | 0.6472× | 0.6429× | +0.66% | 0.8778× | 0.8907× | -1.44% |
| bicg | 0.5352× | 0.5313× | +0.74% | 0.6559× | 0.6418× | +2.19% |

Absolute intervals for Deriche, Gram–Schmidt and MVT appear in pooled-optimization.json. All original and decoded benchmark sources use their existing compact timing and correctness boundaries.

## First full sweep and frozen holdout

Compiler commit `90fdf7c56f5c760bf609f85114cf877cde7d5191`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.828× | 0.828× | +0.02% | -1.78% to +1.48% |
| Optimization | Compiled entry | 15/15 | 0.866× | 0.858× | +0.95% | -0.96% to +2.57% |
| Holdout | Complete call | 15/15 | 5.544× | 5.494× | +0.92% | -1.10% to +2.95% |
| Holdout | Compiled entry | 15/15 | 5.424× | 5.443× | -0.35% | -2.89% to +1.34% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 14/15 | 15/15 | mvt (<1.000×), seidel-2d (0.994×), deriche (0.979×), cholesky (0.973×), gramschmidt (0.964×), durbin (0.946×), nussinov (0.915×), correlation (0.898×), 2mm (0.870×), doitgen (0.784×), 3mm (0.736×), atax (0.700×), gemm (0.678×), covariance (0.653×), bicg (0.535×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 12/15 | 13/15 | seidel-2d (0.987×), deriche (0.982×), 2mm (0.975×), gramschmidt (0.941×), correlation (0.930×), covariance (0.902×), cholesky (0.889×), atax (0.813×), nussinov (0.788×), mvt (0.735×), doitgen (0.722×), gemm (0.645×), bicg (0.634×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| mvt | 1.000× | 1.000× | +0.00% | 0.677× | 0.735× | -7.88% |
| seidel-2d | 0.992× | 0.994× | -0.24% | 0.989× | 0.987× | +0.20% |
| deriche | 0.979× | 0.979× | +0.07% | 0.985× | 0.982× | +0.30% |
| cholesky | 0.990× | 0.973× | +1.76% | 0.874× | 0.889× | -1.73% |
| gramschmidt | 1.030× | 0.964× | +6.87% | 0.971× | 0.941× | +3.10% |
| durbin | 0.906× | 0.946× | -4.25% | 1.079× | 1.032× | +4.58% |
| nussinov | 0.952× | 0.915× | +4.08% | 0.865× | 0.788× | +9.88% |
| correlation | 0.869× | 0.898× | -3.31% | 0.925× | 0.930× | -0.54% |
| 2mm | 0.860× | 0.870× | -1.19% | 1.050× | 0.975× | +7.69% |
| doitgen | 0.772× | 0.784× | -1.54% | 0.764× | 0.722× | +5.77% |
| 3mm | 0.773× | 0.736× | +4.98% | 1.008× | 1.051× | -4.03% |
| atax | 0.675× | 0.700× | -3.60% | 0.813× | 0.813× | +0.00% |
| gemm | 0.683× | 0.678× | +0.72% | 0.619× | 0.645× | -3.95% |
| covariance | 0.632× | 0.653× | -3.32% | 0.884× | 0.902× | -2.08% |
| bicg | 0.535× | 0.535× | +0.00% | 0.662× | 0.634× | +4.48% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.902× | 22.754× | +0.65% | 23.569× | 23.725× | -0.66% |
| adi | 20.202× | 20.278× | -0.37% | 20.491× | 20.432× | +0.29% |
| ludcmp | 19.911× | 19.917× | -0.03% | 23.400× | 23.452× | -0.22% |
| jacobi-2d | 15.835× | 15.960× | -0.78% | 14.298× | 14.141× | +1.11% |
| jacobi-1d | 11.190× | 10.954× | +2.15% | 9.729× | 10.185× | -4.48% |
| heat-3d | 9.958× | 9.934× | +0.24% | 10.007× | 9.902× | +1.06% |
| floyd-warshall | 8.656× | 8.739× | -0.95% | 7.595× | 7.573× | +0.30% |
| fdtd-2d | 7.229× | 7.482× | -3.38% | 7.407× | 7.522× | -1.54% |
| gemver | 3.909× | 3.704× | +5.51% | 3.420× | 3.465× | -1.31% |
| trmm | 2.184× | 2.053× | +6.37% | 1.477× | 1.561× | -5.38% |
| symm | 1.970× | 2.048× | -3.81% | 1.857× | 1.760× | +5.51% |
| syr2k | 1.908× | 1.867× | +2.21% | 1.759× | 1.727× | +1.86% |
| gesummv | 1.753× | 1.802× | -2.75% | 2.541× | 2.645× | -3.95% |
| syrk | 1.690× | 1.647× | +2.65% | 1.620× | 1.523× | +6.36% |
| trisolv | 1.486× | 1.392× | +6.80% | 1.721× | 1.781× | -3.37% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.189× | 1.100× | +8.05% |
| 3mm | 1.034× | 1.093× | -5.43% |
| atax | 0.846× | 0.800× | +5.77% |
| doitgen | 0.685× | 0.692× | -1.00% |
| gemm | 0.647× | 0.652× | -0.71% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 11/15 | 13/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.800×), doitgen (0.692×), gemm (0.652×) |
| Holdout | 0/15 | — | — | No direct measurement |
