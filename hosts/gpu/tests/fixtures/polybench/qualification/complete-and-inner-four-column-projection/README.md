# Complete-call and compiled-entry PolyBench timings

The optimization set selected two ordered projection column pairs with shared packed factors. The fixed holdout ran after PR #1001 commit `ca89350608` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed compiled programs are gramschmidt. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Gram–Schmidt uses 98 four-column groups, 14 two-column groups, and 15 scalar tails. The 8,400 by-element paired multiplies, buffer allocation, and original term order remain. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `8aaaa700ee91c442cb780397221f7af074fa48df`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.005× | 1.002× | +0.37% | -2.35% to +3.16% |
| Optimization | Compiled entry | 15/15 | 1.051× | 1.048× | +0.35% | -1.46% to +1.84% |
| Holdout | Complete call | 15/15 | 5.519× | 5.564× | -0.81% | -2.14% to +0.47% |
| Holdout | Compiled entry | 15/15 | 5.567× | 5.545× | +0.39% | -1.06% to +1.88% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 9/15 | seidel-2d (0.992×), deriche (0.972×), nussinov (0.940×), correlation (0.923×), gemm (0.835×), bicg (0.817×), atax (0.805×), doitgen (0.793×), covariance (0.644×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 10/15 | deriche (0.998×), seidel-2d (0.993×), atax (0.983×), correlation (0.960×), gemm (0.951×), nussinov (0.917×), cholesky (0.914×), covariance (0.901×), bicg (0.778×), doitgen (0.727×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| mvt | 1.509× | 1.599× | -5.65% | 1.062× | 1.031× | +3.05% |
| gramschmidt | 1.586× | 1.550× | +2.28% | 1.387× | 1.411× | -1.67% |
| 2mm | 1.355× | 1.428× | -5.10% | 1.753× | 1.765× | -0.69% |
| durbin | 1.102× | 1.154× | -4.45% | 1.279× | 1.230× | +4.00% |
| 3mm | 1.116× | 1.049× | +6.37% | 1.669× | 1.677× | -0.47% |
| cholesky | 1.000× | 1.021× | -2.02% | 0.941× | 0.914× | +2.87% |
| seidel-2d | 0.992× | 0.992× | -0.02% | 0.993× | 0.993× | -0.04% |
| deriche | 0.975× | 0.972× | +0.29% | 0.994× | 0.998× | -0.37% |
| nussinov | 0.934× | 0.940× | -0.66% | 0.820× | 0.917× | -10.59% |
| correlation | 0.906× | 0.923× | -1.87% | 0.970× | 0.960× | +1.02% |
| gemm | 0.835× | 0.835× | +0.00% | 0.926× | 0.951× | -2.57% |
| bicg | 0.860× | 0.817× | +5.24% | 0.805× | 0.778× | +3.51% |
| atax | 0.793× | 0.805× | -1.47% | 1.051× | 0.983× | +6.91% |
| doitgen | 0.864× | 0.793× | +8.97% | 0.741× | 0.727× | +1.94% |
| covariance | 0.676× | 0.644× | +4.96% | 0.896× | 0.901× | -0.53% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.092× | 22.949× | +0.62% | 23.659× | 23.793× | -0.56% |
| adi | 20.232× | 20.501× | -1.31% | 20.534× | 20.613× | -0.38% |
| ludcmp | 19.973× | 20.286× | -1.54% | 22.490× | 22.148× | +1.55% |
| jacobi-2d | 15.989× | 16.047× | -0.36% | 14.596× | 14.624× | -0.19% |
| jacobi-1d | 11.403× | 11.604× | -1.73% | 10.547× | 10.548× | -0.01% |
| heat-3d | 9.876× | 9.982× | -1.06% | 10.107× | 10.139× | -0.32% |
| floyd-warshall | 8.677× | 8.679× | -0.01% | 7.743× | 7.727× | +0.21% |
| fdtd-2d | 7.266× | 7.328× | -0.85% | 7.352× | 7.442× | -1.22% |
| gemver | 3.742× | 3.585× | +4.38% | 3.477× | 3.465× | +0.34% |
| gesummv | 2.014× | 2.071× | -2.73% | 2.542× | 2.542× | +0.00% |
| trmm | 2.046× | 2.016× | +1.53% | 1.687× | 1.569× | +7.50% |
| symm | 1.856× | 1.886× | -1.58% | 1.776× | 1.882× | -5.63% |
| syr2k | 1.794× | 1.788× | +0.36% | 1.763× | 1.750× | +0.72% |
| trisolv | 1.623× | 1.667× | -2.63% | 2.062× | 2.021× | +2.04% |
| syrk | 1.519× | 1.597× | -4.85% | 1.641× | 1.605× | +2.23% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.641× | 1.577× | +4.06% |
| 3mm | 1.263× | 1.203× | +4.95% |
| atax | 0.867× | 0.783× | +10.62% |
| gemm | 0.642× | 0.686× | -6.43% |
| doitgen | 0.664× | 0.644× | +3.14% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.783×), gemm (0.686×), doitgen (0.644×) |
| Holdout | 0/15 | — | — | No direct measurement |
