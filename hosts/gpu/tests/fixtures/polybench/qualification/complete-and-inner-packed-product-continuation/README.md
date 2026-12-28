# Complete-call and compiled-entry PolyBench timings

The optimization set selected the separate packed arithmetic function for a private sole-use producer. The fixed holdout ran after PR #1001 commit `7840c223ac` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed compiled programs are 3mm. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The 3mm private producer writes packed bands consumed directly by the final product. Reached reduction instructions drop from 51,424 to 41,136 while 10,800 paired multiplies and additions each still execute. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `a2a9201a7bee2b4496a1ecaee59c12e587725ceb`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.988× | 0.993× | -0.57% | -2.92% to +2.70% |
| Optimization | Compiled entry | 15/15 | 1.051× | 1.022× | +2.78% | -0.40% to +4.60% |
| Holdout | Complete call | 15/15 | 5.476× | 5.427× | +0.90% | -0.16% to +1.96% |
| Holdout | Compiled entry | 15/15 | 5.539× | 5.513× | +0.46% | -0.88% to +2.65% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | cholesky (0.997×), deriche (0.993×), seidel-2d (0.992×), bicg (0.942×), atax (0.913×), correlation (0.880×), gemm (0.822×), doitgen (0.803×), nussinov (0.792×), covariance (0.634×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 10/15 | gemm (0.990×), seidel-2d (0.989×), deriche (0.987×), atax (0.968×), correlation (0.965×), cholesky (0.883×), covariance (0.877×), nussinov (0.836×), doitgen (0.757×), bicg (0.746×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.500× | 1.482× | +1.21% | 1.440× | 1.458× | -1.24% |
| mvt | 1.562× | 1.438× | +8.61% | 1.186× | 1.067× | +11.12% |
| 2mm | 1.342× | 1.299× | +3.37% | 1.605× | 1.651× | -2.81% |
| durbin | 1.180× | 1.154× | +2.24% | 1.323× | 1.323× | +0.03% |
| 3mm | 1.076× | 1.153× | -6.62% | 1.680× | 1.240× | +35.49% |
| cholesky | 0.953× | 0.997× | -4.35% | 0.883× | 0.883× | +0.00% |
| deriche | 0.990× | 0.993× | -0.29% | 0.995× | 0.987× | +0.82% |
| seidel-2d | 0.996× | 0.992× | +0.34% | 0.989× | 0.989× | +0.08% |
| bicg | 0.919× | 0.942× | -2.46% | 0.733× | 0.746× | -1.76% |
| atax | 0.864× | 0.913× | -5.35% | 1.000× | 0.968× | +3.32% |
| correlation | 0.871× | 0.880× | -0.94% | 0.916× | 0.965× | -5.13% |
| gemm | 0.861× | 0.822× | +4.83% | 1.005× | 0.990× | +1.48% |
| doitgen | 0.772× | 0.803× | -3.76% | 0.764× | 0.757× | +0.90% |
| nussinov | 0.748× | 0.792× | -5.52% | 0.887× | 0.836× | +6.08% |
| covariance | 0.643× | 0.634× | +1.47% | 0.868× | 0.877× | -1.07% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.054× | 22.871× | +0.80% | 23.734× | 23.729× | +0.02% |
| adi | 20.026× | 20.295× | -1.32% | 20.528× | 20.325× | +1.00% |
| ludcmp | 19.936× | 20.153× | -1.08% | 22.938× | 22.959× | -0.09% |
| jacobi-2d | 16.036× | 15.759× | +1.76% | 14.515× | 14.320× | +1.36% |
| jacobi-1d | 10.781× | 10.416× | +3.50% | 10.535× | 10.736× | -1.88% |
| heat-3d | 9.975× | 9.887× | +0.89% | 9.999× | 10.084× | -0.84% |
| floyd-warshall | 8.720× | 8.766× | -0.53% | 7.666× | 7.586× | +1.05% |
| fdtd-2d | 7.413× | 7.356× | +0.78% | 7.441× | 7.362× | +1.08% |
| gemver | 3.678× | 3.701× | -0.61% | 3.536× | 3.560× | -0.68% |
| trmm | 2.039× | 1.977× | +3.10% | 1.591× | 1.526× | +4.25% |
| symm | 1.963× | 1.940× | +1.22% | 1.918× | 1.895× | +1.23% |
| gesummv | 1.855× | 1.881× | -1.39% | 2.453× | 2.354× | +4.20% |
| syr2k | 1.842× | 1.814× | +1.57% | 1.692× | 1.695× | -0.18% |
| syrk | 1.575× | 1.606× | -1.96% | 1.605× | 1.597× | +0.50% |
| trisolv | 1.468× | 1.370× | +7.18% | 2.021× | 2.101× | -3.79% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.471× | 1.494× | -1.55% |
| 3mm | 1.161× | 1.137× | +2.09% |
| atax | 0.922× | 0.844× | +9.24% |
| doitgen | 0.699× | 0.692× | +0.99% |
| gemm | 0.636× | 0.670× | -5.06% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.844×), doitgen (0.692×), gemm (0.670×) |
| Holdout | 0/15 | — | — | No direct measurement |
