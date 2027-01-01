# Complete-call and compiled-entry PolyBench timings

The optimization set selected shared AArch64 address and scalar-lane lowering for private projection. The fixed holdout ran after PR #1001 commit `93e28b03f5` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed optimization programs are gramschmidt. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Gram–Schmidt retains a shared row-offset base and multiplies the odd tail directly by its packed factor lanes. The reached phase executes 14,515 fewer integer adds and removes all 525 vector stack transfers. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-projection-operand-lowering/README.md)

Compiler commit `aa29bf845a434508c9ca7df284b4ef62b8bbbb2a`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.955× | 0.949× | +0.64% | -2.34% to +2.54% |
| Optimization | Compiled entry | 15/15 | 0.983× | 0.990× | -0.76% | -2.54% to +1.60% |
| Holdout | Complete call | 15/15 | 5.536× | 5.527× | +0.16% | -1.09% to +1.41% |
| Holdout | Compiled entry | 15/15 | 5.484× | 5.481× | +0.05% | -1.81% to +1.79% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.993×), deriche (0.977×), cholesky (0.976×), correlation (0.949×), atax (0.876×), doitgen (0.874×), nussinov (0.851×), gemm (0.839×), covariance (0.637×), bicg (0.628×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 11/15 | atax (<1.000×), mvt (<1.000×), gemm (0.990×), seidel-2d (0.990×), deriche (0.983×), correlation (0.965×), cholesky (0.878×), nussinov (0.864×), covariance (0.854×), doitgen (0.748×), bicg (0.603×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 2mm | 1.517× | 1.333× | +13.83% | 1.696× | 1.696× | +0.00% |
| gramschmidt | 1.463× | 1.317× | +11.10% | 1.238× | 1.190× | +4.01% |
| durbin | 1.132× | 1.132× | +0.03% | 1.156× | 1.204× | -3.93% |
| mvt | 1.138× | 1.103× | +3.15% | 0.913× | 1.000× | -8.65% |
| 3mm | 1.000× | 1.061× | -5.74% | 1.363× | 1.311× | +3.96% |
| seidel-2d | 0.993× | 0.993× | -0.06% | 0.988× | 0.990× | -0.20% |
| deriche | 0.999× | 0.977× | +2.26% | 0.989× | 0.983× | +0.60% |
| cholesky | 0.990× | 0.976× | +1.39% | 0.853× | 0.878× | -2.87% |
| correlation | 0.905× | 0.949× | -4.54% | 0.925× | 0.965× | -4.13% |
| atax | 0.938× | 0.876× | +7.07% | 1.000× | 1.000× | +0.00% |
| doitgen | 0.735× | 0.874× | -15.89% | 0.742× | 0.748× | -0.92% |
| nussinov | 0.865× | 0.851× | +1.64% | 0.851× | 0.864× | -1.47% |
| gemm | 0.824× | 0.839× | -1.78% | 0.975× | 0.990× | -1.50% |
| covariance | 0.653× | 0.637× | +2.51% | 0.873× | 0.854× | +2.20% |
| bicg | 0.616× | 0.628× | -1.82% | 0.617× | 0.603× | +2.24% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.869× | 22.747× | +0.53% | 23.503× | 23.391× | +0.48% |
| adi | 20.189× | 20.333× | -0.71% | 20.611× | 20.556× | +0.27% |
| ludcmp | 19.621× | 19.458× | +0.84% | 22.933× | 22.905× | +0.12% |
| jacobi-2d | 15.821× | 15.923× | -0.64% | 14.461× | 14.450× | +0.08% |
| jacobi-1d | 11.741× | 11.192× | +4.91% | 9.599× | 9.645× | -0.48% |
| heat-3d | 10.112× | 9.880× | +2.35% | 9.964× | 9.970× | -0.06% |
| floyd-warshall | 8.811× | 8.713× | +1.13% | 7.601× | 7.547× | +0.71% |
| fdtd-2d | 7.308× | 7.317× | -0.12% | 7.479× | 7.346× | +1.80% |
| gemver | 3.747× | 3.689× | +1.56% | 3.366× | 3.222× | +4.49% |
| gesummv | 1.999× | 2.014× | -0.75% | 2.541× | 2.478× | +2.54% |
| trmm | 1.938× | 2.000× | -3.07% | 1.497× | 1.613× | -7.20% |
| symm | 1.846× | 1.888× | -2.20% | 1.907× | 1.901× | +0.31% |
| trisolv | 1.708× | 1.784× | -4.26% | 2.020× | 2.058× | -1.86% |
| syr2k | 1.772× | 1.750× | +1.25% | 1.745× | 1.742× | +0.18% |
| syrk | 1.583× | 1.551× | +2.03% | 1.622× | 1.626× | -0.24% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.561× | 1.525× | +2.38% |
| 3mm | 1.153× | 1.170× | -1.37% |
| atax | 0.817× | 0.866× | -5.72% |
| gemm | 0.668× | 0.668× | -0.02% |
| doitgen | 0.653× | 0.639× | +2.15% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.866×), gemm (0.668×), doitgen (0.639×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | seidel-2d | 0.99327× | 0.980× to 0.999× |
| Complete call | deriche | 0.97716× | 0.961× to 0.991× |
| Complete call | cholesky | 0.97632× | 0.949× to 1.047× |
| Compiled entry | atax | 0.99995× | 0.935× to 1.072× |
| Compiled entry | mvt | 0.99990× | 0.913× to 1.107× |
| Compiled entry | gemm | 0.98999× | 0.926× to 1.029× |
| Compiled entry | seidel-2d | 0.98972× | 0.966× to 1.011× |
| Compiled entry | deriche | 0.98319× | 0.970× to 0.993× |
| Compiled entry | correlation | 0.96532× | 0.931× to 1.000× |
