# Complete-call and compiled-entry PolyBench timings

The optimization set selected shared input loads across each pair of streamed producer dots. The independent holdout ran after PR #1001 commit `d0b580dd02` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were atax. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `b6fe005bfc42b1ffb9e35f4d76c40e3f9af24da6`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.211× | 1.187× | +2.01% | -0.75% to +4.89% |
| Optimization | Compiled entry | 15/15 | 1.222× | 1.236× | -1.12% | -2.45% to +0.75% |
| Holdout | Complete call | 15/15 | 5.463× | 5.458× | +0.10% | -1.60% to +1.91% |
| Holdout | Compiled entry | 15/15 | 5.474× | 5.454× | +0.35% | -2.48% to +2.71% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 6/15 | 8/15 | correlation (0.996×), seidel-2d (0.996×), deriche (0.986×), nussinov (0.908×), atax (0.865×), gemm (0.853×), covariance (0.828×), doitgen (0.744×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 4/15 | correlation (0.995×), seidel-2d (0.990×), nussinov (0.911×), doitgen (0.736×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.131× | 3.161× | -0.94% | 2.491× | 2.533× | -1.66% |
| 3mm | 2.112× | 2.124× | -0.55% | 1.815× | 1.823× | -0.45% |
| mvt | 1.966× | 1.897× | +3.67% | 1.436× | 1.436× | +0.03% |
| cholesky | 1.503× | 1.480× | +1.61% | 1.358× | 1.326× | +2.39% |
| 2mm | 1.282× | 1.282× | +0.00% | 2.346× | 2.371× | -1.04% |
| durbin | 1.158× | 1.237× | -6.36% | 1.250× | 1.316× | -5.07% |
| bicg | 1.155× | 1.083× | +6.57% | 1.059× | 1.044× | +1.39% |
| correlation | 1.004× | 0.996× | +0.86% | 1.000× | 0.995× | +0.48% |
| seidel-2d | 0.972× | 0.996× | -2.38% | 0.989× | 0.990× | -0.10% |
| deriche | 1.001× | 0.986× | +1.59% | 1.002× | 1.001× | +0.15% |
| nussinov | 0.895× | 0.908× | -1.44% | 0.908× | 0.911× | -0.32% |
| atax | 0.951× | 0.865× | +9.84% | 1.125× | 1.178× | -4.55% |
| gemm | 0.828× | 0.853× | -2.87% | 0.970× | 1.030× | -5.84% |
| covariance | 0.786× | 0.828× | -5.10% | 1.028× | 1.047× | -1.81% |
| doitgen | 0.970× | 0.744× | +30.40% | 0.736× | 0.736× | +0.02% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.204× | 23.387× | -0.78% | 23.012× | 22.987× | +0.11% |
| ludcmp | 20.270× | 20.501× | -1.13% | 22.210× | 22.474× | -1.17% |
| adi | 20.021× | 20.112× | -0.45% | 20.437× | 20.385× | +0.25% |
| jacobi-2d | 15.628× | 15.629× | -0.00% | 14.717× | 14.795× | -0.52% |
| jacobi-1d | 11.143× | 11.191× | -0.43% | 10.095× | 10.380× | -2.74% |
| heat-3d | 9.980× | 9.928× | +0.52% | 10.200× | 10.067× | +1.32% |
| floyd-warshall | 8.737× | 8.734× | +0.04% | 7.606× | 7.667× | -0.80% |
| fdtd-2d | 7.322× | 7.434× | -1.50% | 7.444× | 7.392× | +0.71% |
| gemver | 3.662× | 3.640× | +0.61% | 3.559× | 3.702× | -3.87% |
| symm | 2.512× | 2.274× | +10.46% | 1.795× | 1.812× | -0.94% |
| gesummv | 1.904× | 1.972× | -3.47% | 2.342× | 2.281× | +2.63% |
| syr2k | 1.794× | 1.828× | -1.88% | 1.768× | 1.694× | +4.33% |
| trmm | 1.581× | 1.597× | -0.96% | 1.729× | 1.682× | +2.80% |
| trisolv | 1.444× | 1.481× | -2.52% | 2.175× | 2.088× | +4.15% |
| syrk | 1.536× | 1.480× | +3.74% | 1.331× | 1.339× | -0.59% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.518× | 1.530× | -0.79% |
| 3mm | 1.264× | 1.312× | -3.66% |
| atax | 0.930× | 0.930× | +0.00% |
| doitgen | 0.667× | 0.640× | +4.26% |
| gemm | 0.636× | 0.612× | +3.98% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.930×), doitgen (0.640×), gemm (0.612×) |
| Holdout | 0/15 | — | — | No direct measurement |
