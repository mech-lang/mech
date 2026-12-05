# Complete-call and compiled-entry PolyBench timings

The optimization set selected grouped retirement for three terminal F64 results. The fixed holdout ran after PR #1001 commit `fd42289221` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Gram–Schmidt is the changed program in the optimization set. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. The prepared executables are byte-identical in both arms. Every baseline complete-call worker matches the previously published worker bytes. The cleanup change was selected before holdout. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Complete consumers retire all three checked F64 results through one heap close. This removes three explicit releases and two discard scans after the results are consumed. The executed numerical instructions and the payload reservations are identical. Retain terminal group retirement after the optimization-only comparisons. Gram–Schmidt complete call moved from 1.173× to 1.100× C (+6.65%, 95% interval +3.10% to +10.11%). The prepared entry uses the same executable in both arms. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-terminal-f64-group-cleanup/README.md)

Compiler commit `84738b413fea1f28ed0fed1568a5400b65c030d6`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.936× | 0.922× | +1.49% | -1.24% to +3.76% |
| Optimization | Compiled entry | 15/15 | 1.112× | 1.110× | +0.10% | -3.60% to +2.71% |
| Holdout | Complete call | 15/15 | 5.540× | 5.553× | -0.23% | -1.10% to +0.68% |
| Holdout | Compiled entry | 15/15 | 5.461× | 5.476× | -0.28% | -0.99% to +1.59% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 9/15 | correlation (<1.000×), 2mm (0.947×), nussinov (0.939×), gemm (0.932×), durbin (0.901×), doitgen (0.883×), covariance (0.702×), atax (0.653×), bicg (0.609×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 5/15 | seidel-2d (0.994×), doitgen (0.906×), nussinov (0.888×), mvt (0.842×), bicg (0.836×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.261× | 1.169× | +7.89% | 1.086× | 1.151× | -5.60% |
| cholesky | 1.172× | 1.137× | +3.02% | 0.991× | 1.009× | -1.75% |
| mvt | 1.103× | 1.088× | +1.40% | 0.882× | 0.842× | +4.69% |
| 3mm | 1.062× | 1.072× | -0.97% | 3.225× | 2.721× | +18.50% |
| deriche | 1.055× | 1.044× | +1.12% | 1.059× | 1.062× | -0.25% |
| seidel-2d | 1.001× | 1.001× | -0.04% | 0.994× | 0.994× | +0.04% |
| correlation | 0.989× | 1.000× | -1.05% | 1.094× | 1.085× | +0.80% |
| 2mm | 1.038× | 0.947× | +9.52% | 1.330× | 1.378× | -3.52% |
| nussinov | 0.924× | 0.939× | -1.64% | 0.896× | 0.888× | +0.94% |
| gemm | 0.955× | 0.932× | +2.46% | 1.293× | 1.392× | -7.12% |
| durbin | 0.923× | 0.901× | +2.43% | 1.059× | 1.119× | -5.30% |
| doitgen | 0.898× | 0.883× | +1.72% | 0.900× | 0.906× | -0.70% |
| covariance | 0.643× | 0.702× | -8.37% | 1.080× | 1.063× | +1.58% |
| atax | 0.725× | 0.653× | +10.99% | 1.062× | 1.031× | +3.05% |
| bicg | 0.582× | 0.609× | -4.35% | 0.823× | 0.836× | -1.49% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.529× | 23.329× | +0.86% | 22.896× | 22.827× | +0.30% |
| ludcmp | 20.874× | 20.696× | +0.86% | 23.217× | 23.049× | +0.73% |
| adi | 20.590× | 20.515× | +0.36% | 20.459× | 20.296× | +0.80% |
| jacobi-2d | 15.571× | 15.545× | +0.16% | 14.365× | 14.357× | +0.06% |
| jacobi-1d | 11.191× | 11.334× | -1.26% | 10.486× | 10.536× | -0.48% |
| heat-3d | 10.115× | 10.075× | +0.39% | 9.973× | 9.953× | +0.19% |
| floyd-warshall | 8.729× | 8.723× | +0.07% | 7.650× | 7.680× | -0.39% |
| fdtd-2d | 7.398× | 7.437× | -0.53% | 7.436× | 7.515× | -1.06% |
| gemver | 3.989× | 3.853× | +3.52% | 3.297× | 3.406× | -3.23% |
| trmm | 2.083× | 2.061× | +1.10% | 1.627× | 1.613× | +0.83% |
| gesummv | 1.944× | 1.971× | -1.39% | 2.422× | 2.422× | +0.00% |
| symm | 1.946× | 1.958× | -0.62% | 1.818× | 1.778× | +2.25% |
| syr2k | 1.783× | 1.764× | +1.07% | 1.705× | 1.733× | -1.62% |
| syrk | 1.564× | 1.630× | -4.05% | 1.563× | 1.567× | -0.25% |
| trisolv | 1.409× | 1.465× | -3.81% | 1.957× | 2.000× | -2.14% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.305× | 1.244× | +4.89% |
| 3mm | 1.025× | 1.000× | +2.52% |
| atax | 0.820× | 0.852× | -3.79% |
| gemm | 0.685× | 0.680× | +0.75% |
| doitgen | 0.660× | 0.667× | -1.00% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 3/15 | 3/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 4/5 | 3mm (1.000×), atax (0.852×), gemm (0.680×), doitgen (0.667×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | deriche | 1.04358× | 1.030× to 1.067× |
| Complete call | seidel-2d | 1.00093× | 0.998× to 1.003× |
| Complete call | correlation | 0.99992× | 0.905× to 1.061× |
| Compiled entry | atax | 1.03100× | 0.985× to 1.187× |
| Compiled entry | cholesky | 1.00898× | 0.944× to 1.062× |
| Compiled entry | seidel-2d | 0.99350× | 0.992× to 0.995× |
