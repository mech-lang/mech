# Complete-call and compiled-entry PolyBench timings

The optimization set selected automatic inline backing for small terminal F64 result pairs. The fixed holdout ran after PR #1001 commit `76c95eae32` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed compiled programs are bicg, mvt. The other 28 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Each changed program moves its two independently registered F64 result spans into the existing owner storage. One 752-byte physical allocation and free disappear in each standard call. Both programs still account for two logical requests and 640 bytes of live payload. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `b975c00e0470d91b8467b89af21ed56e4b88ea2d`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.011× | 0.997× | +1.42% | -0.75% to +3.31% |
| Optimization | Compiled entry | 15/15 | 1.045× | 1.046× | -0.09% | -1.59% to +2.43% |
| Holdout | Complete call | 15/15 | 5.564× | 5.610× | -0.82% | -1.80% to +0.80% |
| Holdout | Compiled entry | 15/15 | 5.585× | 5.513× | +1.31% | +0.07% to +2.36% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.993×), correlation (0.987×), deriche (0.984×), cholesky (0.981×), atax (0.918×), nussinov (0.915×), gemm (0.839×), bicg (0.772×), doitgen (0.739×), covariance (0.624×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 9/15 | gemm (0.995×), deriche (0.994×), seidel-2d (0.989×), correlation (0.945×), covariance (0.920×), cholesky (0.909×), nussinov (0.850×), doitgen (0.783×), bicg (0.724×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.503× | 1.554× | -3.31% | 1.455× | 1.483× | -1.89% |
| mvt | 1.656× | 1.414× | +17.10% | 1.061× | 1.061× | +0.03% |
| 2mm | 1.362× | 1.371× | -0.63% | 1.717× | 1.776× | -3.31% |
| durbin | 1.177× | 1.228× | -4.13% | 1.313× | 1.344× | -2.34% |
| 3mm | 1.073× | 1.091× | -1.70% | 1.347× | 1.258× | +7.06% |
| seidel-2d | 0.992× | 0.993× | -0.04% | 0.988× | 0.989× | -0.06% |
| correlation | 0.942× | 0.987× | -4.64% | 0.927× | 0.945× | -1.95% |
| deriche | 0.996× | 0.984× | +1.25% | 0.994× | 0.994× | -0.07% |
| cholesky | 0.984× | 0.981× | +0.32% | 0.918× | 0.909× | +1.00% |
| atax | 0.870× | 0.918× | -5.17% | 1.064× | 1.112× | -4.31% |
| nussinov | 0.896× | 0.915× | -2.16% | 0.872× | 0.850× | +2.50% |
| gemm | 0.825× | 0.839× | -1.67% | 0.967× | 0.995× | -2.84% |
| bicg | 0.902× | 0.772× | +16.82% | 0.829× | 0.724× | +14.57% |
| doitgen | 0.818× | 0.739× | +10.74% | 0.750× | 0.783× | -4.20% |
| covariance | 0.636× | 0.624× | +1.89% | 0.884× | 0.920× | -3.90% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.532× | 23.615× | -0.35% | 24.653× | 24.422× | +0.95% |
| adi | 20.491× | 20.813× | -1.55% | 21.448× | 21.500× | -0.24% |
| ludcmp | 20.127× | 19.986× | +0.71% | 23.270× | 22.750× | +2.28% |
| jacobi-2d | 15.723× | 15.723× | +0.00% | 14.568× | 14.523× | +0.31% |
| jacobi-1d | 11.740× | 11.640× | +0.85% | 10.509× | 10.209× | +2.94% |
| heat-3d | 9.924× | 9.974× | -0.50% | 9.891× | 9.970× | -0.80% |
| floyd-warshall | 8.833× | 8.793× | +0.45% | 7.980× | 7.973× | +0.09% |
| fdtd-2d | 7.511× | 7.444× | +0.90% | 7.614× | 7.626× | -0.16% |
| gemver | 3.851× | 3.901× | -1.28% | 3.315× | 3.360× | -1.34% |
| trmm | 2.000× | 2.048× | -2.33% | 1.631× | 1.564× | +4.29% |
| gesummv | 1.985× | 2.000× | -0.73% | 2.512× | 2.383× | +5.40% |
| symm | 1.829× | 1.852× | -1.28% | 1.772× | 1.743× | +1.64% |
| syr2k | 1.819× | 1.777× | +2.33% | 1.690× | 1.706× | -0.93% |
| trisolv | 1.600× | 1.728× | -7.42% | 2.239× | 2.109× | +6.16% |
| syrk | 1.579× | 1.607× | -1.73% | 1.558× | 1.566× | -0.49% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.478× | 1.422× | +3.90% |
| 3mm | 1.193× | 1.169× | +2.05% |
| atax | 0.864× | 0.864× | -0.04% |
| doitgen | 0.643× | 0.669× | -3.89% |
| gemm | 0.676× | 0.625× | +8.26% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.864×), doitgen (0.669×), gemm (0.625×) |
| Holdout | 0/15 | — | — | No direct measurement |
