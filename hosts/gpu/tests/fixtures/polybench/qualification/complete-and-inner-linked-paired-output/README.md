# Complete-call and compiled-entry PolyBench timings

The optimization set selected aligned paired backing with runtime support selected from the Object imports. The fixed holdout ran after PR #1001 commit `1e5699cd39` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms use the same compact runtime source. The MVT candidate link enables the paired allocator and release handler required by its Object imports. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

MVT is the sole change to the linked executables in the complete-call and compiled-entry comparisons. The other 29 programs match release in both source forms. All 15 programs contribute to the optimization-set geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `ca6e7f4ba93a092c0e406b5ae0936952569476b1`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.048× | 1.045× | +0.24% | -2.41% to +3.18% |
| Optimization | Compiled entry | 15/15 | 1.101× | 1.091× | +0.85% | -1.64% to +2.21% |
| Holdout | Complete call | 15/15 | 5.562× | 5.542× | +0.35% | -1.23% to +1.64% |
| Holdout | Compiled entry | 15/15 | 5.454× | 5.473× | -0.35% | -1.69% to +1.59% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.994×), bicg (0.989×), deriche (0.977×), cholesky (0.963×), correlation (0.902×), nussinov (0.888×), atax (0.880×), gemm (0.841×), doitgen (0.799×), covariance (0.760×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 7/15 | seidel-2d (0.987×), deriche (0.976×), correlation (0.933×), bicg (0.904×), cholesky (0.886×), nussinov (0.847×), doitgen (0.752×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.118× | 1.893× | +11.87% | 1.633× | 1.633× | +0.00% |
| mvt | 1.834× | 1.759× | +4.27% | 1.300× | 1.133× | +14.72% |
| 2mm | 1.588× | 1.530× | +3.85% | 1.663× | 1.663× | +0.00% |
| durbin | 1.139× | 1.089× | +4.63% | 1.291× | 1.258× | +2.58% |
| 3mm | 1.054× | 1.054× | +0.00% | 1.771× | 1.737× | +1.96% |
| seidel-2d | 0.990× | 0.994× | -0.34% | 0.988× | 0.987× | +0.08% |
| bicg | 0.910× | 0.989× | -7.94% | 0.945× | 0.904× | +4.55% |
| deriche | 0.987× | 0.977× | +1.02% | 0.974× | 0.976× | -0.22% |
| cholesky | 0.950× | 0.963× | -1.39% | 0.889× | 0.886× | +0.36% |
| correlation | 0.903× | 0.902× | +0.01% | 0.918× | 0.933× | -1.57% |
| nussinov | 0.868× | 0.888× | -2.19% | 0.873× | 0.847× | +3.09% |
| atax | 0.879× | 0.880× | -0.03% | 1.069× | 1.104× | -3.11% |
| gemm | 0.806× | 0.841× | -4.13% | 0.990× | 1.025× | -3.41% |
| doitgen | 0.762× | 0.799× | -4.60% | 0.738× | 0.752× | -1.83% |
| covariance | 0.760× | 0.760× | +0.00% | 1.033× | 1.066× | -3.10% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.120× | 23.213× | -0.40% | 22.932× | 23.420× | -2.08% |
| adi | 20.148× | 20.089× | +0.29% | 20.379× | 20.393× | -0.07% |
| ludcmp | 20.386× | 19.950× | +2.19% | 22.715× | 22.447× | +1.19% |
| jacobi-2d | 15.703× | 15.792× | -0.56% | 14.392× | 14.392× | +0.00% |
| jacobi-1d | 11.289× | 11.542× | -2.19% | 10.243× | 10.054× | +1.89% |
| heat-3d | 9.842× | 9.923× | -0.81% | 9.942× | 9.970× | -0.28% |
| floyd-warshall | 8.785× | 8.703× | +0.94% | 7.667× | 7.582× | +1.13% |
| fdtd-2d | 7.184× | 7.272× | -1.22% | 7.335× | 7.353× | -0.25% |
| gemver | 4.048× | 3.964× | +2.10% | 3.433× | 3.389× | +1.31% |
| trmm | 2.142× | 2.063× | +3.81% | 1.572× | 1.579× | -0.42% |
| gesummv | 2.000× | 2.041× | -1.99% | 2.091× | 2.182× | -4.16% |
| symm | 1.946× | 1.915× | +1.58% | 1.831× | 1.809× | +1.24% |
| syr2k | 1.816× | 1.807× | +0.53% | 1.732× | 1.728× | +0.19% |
| trisolv | 1.462× | 1.526× | -4.23% | 2.288× | 2.354× | -2.81% |
| syrk | 1.610× | 1.524× | +5.68% | 1.567× | 1.598× | -1.97% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.465× | 1.477× | -0.79% |
| 3mm | 1.218× | 1.260× | -3.33% |
| atax | 0.964× | 0.912× | +5.77% |
| doitgen | 0.639× | 0.653× | -2.09% |
| gemm | 0.644× | 0.644× | -0.02% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.912×), doitgen (0.653×), gemm (0.644×) |
| Holdout | 0/15 | — | — | No direct measurement |
