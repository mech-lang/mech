# Complete-call and compiled-entry PolyBench timings

The optimization set selected the register-only compact runtime route for terminal inline F64 result pairs. The fixed holdout ran after PR #1001 commit `eb8d1dff1b` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Every emitted Object is byte-identical. The revised compact runtime changes the workers for bicg, mvt. The remaining 28 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The new inline path eliminates the allocator stack frame, initializes the existing independent slots directly, and retires each result without the generic layout and deallocator path. The logical request and byte counters and the two published owners are preserved. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-inline-terminal-pair-runtime/README.md)

Compiler commit `71df3d455b47bda6b256db827bc36a98bd0677aa`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.986× | 0.976× | +1.08% | -0.91% to +3.86% |
| Optimization | Compiled entry | 15/15 | 0.973× | 0.975× | -0.22% | -2.66% to +1.54% |
| Holdout | Complete call | 15/15 | 5.428× | 5.378× | +0.94% | -0.44% to +2.46% |
| Holdout | Compiled entry | 15/15 | 5.475× | 5.487× | -0.21% | -1.59% to +1.33% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 11/15 | seidel-2d (0.989×), 3mm (0.982×), cholesky (0.977×), deriche (0.976×), correlation (0.958×), atax (0.924×), nussinov (0.897×), gemm (0.849×), doitgen (0.815×), covariance (0.674×), bicg (0.651×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | deriche (<1.000×), seidel-2d (0.988×), gemm (0.946×), correlation (0.897×), covariance (0.877×), cholesky (0.871×), nussinov (0.866×), mvt (0.853×), doitgen (0.729×), bicg (0.608×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 2mm | 1.532× | 1.458× | +5.06% | 1.624× | 1.577× | +2.99% |
| gramschmidt | 1.363× | 1.345× | +1.29% | 1.241× | 1.241× | +0.01% |
| mvt | 1.250× | 1.303× | -4.11% | 0.836× | 0.853× | -1.94% |
| durbin | 1.162× | 1.216× | -4.48% | 1.225× | 1.258× | -2.58% |
| seidel-2d | 1.012× | 0.989× | +2.25% | 0.988× | 0.988× | +0.00% |
| 3mm | 0.994× | 0.982× | +1.22% | 1.242× | 1.233× | +0.68% |
| cholesky | 0.990× | 0.977× | +1.36% | 0.865× | 0.871× | -0.71% |
| deriche | 0.996× | 0.976× | +2.05% | 0.988× | 1.000× | -1.17% |
| correlation | 0.891× | 0.958× | -6.97% | 0.931× | 0.897× | +3.83% |
| atax | 0.987× | 0.924× | +6.87% | 1.034× | 1.069× | -3.21% |
| nussinov | 0.901× | 0.897× | +0.40% | 0.970× | 0.866× | +12.01% |
| gemm | 0.854× | 0.849× | +0.61% | 0.907× | 0.946× | -4.15% |
| doitgen | 0.896× | 0.815× | +9.92% | 0.722× | 0.729× | -0.94% |
| covariance | 0.652× | 0.674× | -3.28% | 0.896× | 0.877× | +2.15% |
| bicg | 0.686× | 0.651× | +5.36% | 0.554× | 0.608× | -8.85% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.595× | 22.294× | +1.35% | 23.779× | 23.785× | -0.02% |
| adi | 20.516× | 20.489× | +0.13% | 20.358× | 20.272× | +0.43% |
| ludcmp | 20.056× | 20.313× | -1.27% | 22.802× | 22.711× | +0.40% |
| jacobi-2d | 15.715× | 15.613× | +0.66% | 14.510× | 14.432× | +0.54% |
| jacobi-1d | 11.689× | 11.341× | +3.08% | 9.785× | 9.513× | +2.86% |
| heat-3d | 10.016× | 9.919× | +0.97% | 9.961× | 10.112× | -1.49% |
| floyd-warshall | 8.721× | 8.747× | -0.31% | 7.644× | 7.586× | +0.76% |
| fdtd-2d | 7.339× | 7.327× | +0.16% | 7.512× | 7.463× | +0.66% |
| gemver | 3.736× | 3.701× | +0.94% | 3.362× | 3.299× | +1.92% |
| gesummv | 1.958× | 2.014× | -2.76% | 2.409× | 2.367× | +1.74% |
| trmm | 2.062× | 1.923× | +7.20% | 1.604× | 1.565× | +2.48% |
| symm | 1.865× | 1.865× | -0.01% | 1.760× | 1.897× | -7.22% |
| syr2k | 1.885× | 1.856× | +1.54% | 1.752× | 1.727× | +1.47% |
| syrk | 1.606× | 1.508× | +6.47% | 1.559× | 1.583× | -1.49% |
| trisolv | 1.123× | 1.164× | -3.52% | 2.128× | 2.255× | -5.64% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.476× | 1.464× | +0.80% |
| 3mm | 1.152× | 1.254× | -8.08% |
| atax | 0.833× | 0.833× | -0.05% |
| doitgen | 0.674× | 0.681× | -1.05% |
| gemm | 0.660× | 0.660× | -0.02% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.833×), doitgen (0.681×), gemm (0.660×) |
| Holdout | 0/15 | — | — | No direct measurement |
