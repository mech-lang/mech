# Complete-call and compiled-entry PolyBench timings

The optimization set selected SIMD accumulation of independent ordered row prefixes and one finite check per private four-cell correction. The fixed holdout ran after PR #1001 commit `25baa838e3` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were cholesky. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `038ab0b31b758b6e4db68ea1e64735d92c01d59b`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.101× | 1.096× | +0.43% | -4.50% to +4.23% |
| Optimization | Compiled entry | 15/15 | 1.153× | 1.138× | +1.34% | -0.67% to +3.32% |
| Holdout | Complete call | 15/15 | 5.524× | 5.549× | -0.45% | -1.16% to +0.81% |
| Holdout | Compiled entry | 15/15 | 5.431× | 5.423× | +0.15% | -0.85% to +1.74% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 9/15 | seidel-2d (0.996×), cholesky (0.993×), correlation (0.992×), deriche (0.978×), nussinov (0.934×), atax (0.916×), doitgen (0.827×), covariance (0.768×), gemm (0.765×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 7/15 | correlation (0.990×), seidel-2d (0.989×), bicg (0.986×), deriche (0.968×), cholesky (0.905×), nussinov (0.852×), doitgen (0.732×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.953× | 1.917× | +1.85% | 1.601× | 1.607× | -0.36% |
| mvt | 1.925× | 1.908× | +0.93% | 1.409× | 1.410× | -0.03% |
| 3mm | 1.905× | 1.756× | +8.49% | 1.820× | 1.829× | -0.47% |
| 2mm | 1.288× | 1.315× | -2.07% | 2.265× | 2.265× | -0.01% |
| durbin | 1.176× | 1.136× | +3.57% | 1.338× | 1.258× | +6.40% |
| bicg | 0.989× | 1.034× | -4.33% | 0.986× | 0.986× | +0.00% |
| seidel-2d | 0.994× | 0.996× | -0.26% | 0.986× | 0.989× | -0.24% |
| cholesky | 1.059× | 0.993× | +6.59% | 0.927× | 0.905× | +2.47% |
| correlation | 0.966× | 0.992× | -2.59% | 1.010× | 0.990× | +2.00% |
| deriche | 0.986× | 0.978× | +0.88% | 0.977× | 0.968× | +0.91% |
| nussinov | 0.872× | 0.934× | -6.61% | 0.913× | 0.852× | +7.13% |
| atax | 0.892× | 0.916× | -2.65% | 1.069× | 1.052× | +1.65% |
| doitgen | 0.786× | 0.827× | -5.03% | 0.747× | 0.732× | +1.96% |
| covariance | 0.794× | 0.768× | +3.32% | 1.019× | 1.019× | +0.00% |
| gemm | 0.809× | 0.765× | +5.77% | 1.030× | 1.040× | -0.96% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.397× | 23.397× | +0.00% | 23.885× | 23.618× | +1.13% |
| adi | 20.374× | 20.478× | -0.51% | 20.320× | 20.482× | -0.79% |
| ludcmp | 20.090× | 20.188× | -0.48% | 22.320× | 22.440× | -0.53% |
| jacobi-2d | 15.930× | 15.867× | +0.40% | 14.460× | 14.235× | +1.58% |
| jacobi-1d | 11.590× | 11.590× | +0.00% | 10.735× | 10.785× | -0.47% |
| heat-3d | 9.761× | 9.775× | -0.14% | 9.942× | 9.951× | -0.10% |
| floyd-warshall | 8.630× | 8.789× | -1.80% | 7.675× | 7.618× | +0.74% |
| fdtd-2d | 7.467× | 7.379× | +1.19% | 7.343× | 7.313× | +0.42% |
| gemver | 3.689× | 3.552× | +3.88% | 3.168× | 2.950× | +7.38% |
| trmm | 2.031× | 1.961× | +3.58% | 1.500× | 1.493× | +0.43% |
| symm | 1.909× | 1.933× | -1.24% | 1.806× | 1.800× | +0.32% |
| gesummv | 1.893× | 1.920× | -1.39% | 2.634× | 2.490× | +5.74% |
| syr2k | 1.811× | 1.770× | +2.32% | 1.712× | 1.753× | -2.34% |
| trisolv | 1.663× | 1.751× | -5.04% | 1.845× | 2.060× | -10.47% |
| syrk | 1.500× | 1.611× | -6.89% | 1.570× | 1.567× | +0.25% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.471× | 1.400× | +5.02% |
| 3mm | 1.356× | 1.365× | -0.61% |
| atax | 0.847× | 0.830× | +2.01% |
| doitgen | 0.676× | 0.662× | +2.08% |
| gemm | 0.646× | 0.646× | +0.02% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.830×), doitgen (0.662×), gemm (0.646×) |
| Holdout | 0/15 | — | — | No direct measurement |
