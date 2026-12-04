# Complete-call and compiled-entry PolyBench timings

The optimization set selected packed row bands across two ordered products and their proved epilogues. The fixed holdout ran after PR #1001 commit `0cc1b204e9` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed optimization programs are 2mm. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

2mm gathers its input into four-row term bands and keeps the completed producer in that same private format. The reached arithmetic uses 3,592 numerical reads instead of 8,472 and preserves the original ordered floating-point operations. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-packed-epilogue-row-bands/README.md)

Compiler commit `70472c9baa59d388a09b5e4bb2986fa831438acd`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.956× | 0.931× | +2.73% | -0.06% to +4.89% |
| Optimization | Compiled entry | 15/15 | 0.990× | 0.997× | -0.70% | -2.18% to +1.13% |
| Holdout | Complete call | 15/15 | 5.530× | 5.471× | +1.07% | -0.51% to +2.06% |
| Holdout | Compiled entry | 15/15 | 5.482× | 5.489× | -0.12% | -1.58% to +1.25% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 9/15 | seidel-2d (0.991×), cholesky (0.967×), atax (0.936×), correlation (0.927×), nussinov (0.848×), gemm (0.825×), doitgen (0.734×), covariance (0.625×), bicg (0.558×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 10/15 | atax (<1.000×), deriche (0.988×), seidel-2d (0.986×), mvt (0.964×), correlation (0.950×), cholesky (0.866×), covariance (0.858×), nussinov (0.835×), doitgen (0.722×), bicg (0.629×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.256× | 1.292× | -2.76% | 1.259× | 1.157× | +8.84% |
| 2mm | 1.525× | 1.243× | +22.69% | 1.663× | 2.012× | -17.36% |
| durbin | 1.173× | 1.200× | -2.24% | 1.310× | 1.310× | +0.00% |
| mvt | 1.140× | 1.140× | +0.00% | 0.892× | 0.964× | -7.42% |
| 3mm | 1.177× | 1.036× | +13.54% | 1.284× | 1.241× | +3.48% |
| deriche | 0.983× | 1.007× | -2.44% | 0.991× | 0.988× | +0.30% |
| seidel-2d | 0.992× | 0.991× | +0.08% | 0.988× | 0.986× | +0.22% |
| cholesky | 0.967× | 0.967× | +0.00% | 0.869× | 0.866× | +0.37% |
| atax | 0.924× | 0.936× | -1.35% | 0.966× | 1.000× | -3.36% |
| correlation | 0.932× | 0.927× | +0.46% | 0.990× | 0.950× | +4.21% |
| nussinov | 0.866× | 0.848× | +2.09% | 0.854× | 0.835× | +2.22% |
| gemm | 0.830× | 0.825× | +0.60% | 0.946× | 1.010× | -6.38% |
| doitgen | 0.739× | 0.734× | +0.79% | 0.743× | 0.722× | +2.88% |
| covariance | 0.615× | 0.625× | -1.47% | 0.877× | 0.858× | +2.20% |
| bicg | 0.640× | 0.558× | +14.54% | 0.643× | 0.629× | +2.24% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.493× | 22.501× | -0.03% | 23.429× | 23.395× | +0.15% |
| adi | 20.249× | 20.179× | +0.35% | 20.210× | 20.220× | -0.05% |
| ludcmp | 19.679× | 19.801× | -0.61% | 22.608× | 22.746× | -0.61% |
| jacobi-2d | 15.563× | 15.694× | -0.83% | 14.581× | 14.379× | +1.40% |
| jacobi-1d | 11.641× | 11.490× | +1.31% | 9.811× | 10.047× | -2.35% |
| heat-3d | 9.962× | 9.962× | -0.00% | 9.967× | 9.951× | +0.16% |
| floyd-warshall | 8.729× | 8.781× | -0.60% | 7.632× | 7.477× | +2.08% |
| fdtd-2d | 7.297× | 7.164× | +1.87% | 7.386× | 7.359× | +0.37% |
| gemver | 3.546× | 3.512× | +0.97% | 3.561× | 3.585× | -0.68% |
| symm | 1.958× | 1.970× | -0.61% | 1.832× | 1.878× | -2.48% |
| gesummv | 2.000× | 1.932× | +3.54% | 2.340× | 2.520× | -7.12% |
| trmm | 1.970× | 1.925× | +2.33% | 1.566× | 1.566× | -0.01% |
| syr2k | 1.841× | 1.793× | +2.66% | 1.755× | 1.764× | -0.54% |
| trisolv | 1.615× | 1.686× | -4.21% | 2.117× | 2.001× | +5.77% |
| syrk | 1.648× | 1.490× | +10.61% | 1.591× | 1.548× | +2.74% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.547× | 1.309× | +18.20% |
| 3mm | 1.173× | 1.190× | -1.40% |
| atax | 0.864× | 0.833× | +3.67% |
| doitgen | 0.671× | 0.644× | +4.24% |
| gemm | 0.644× | 0.634× | +1.53% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.833×), doitgen (0.644×), gemm (0.634×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | 3mm | 1.03644× | 0.951× to 1.158× |
| Complete call | deriche | 1.00723× | 0.980× to 1.018× |
| Complete call | seidel-2d | 0.99130× | 0.975× to 1.007× |
| Complete call | cholesky | 0.96702× | 0.935× to 1.024× |
| Compiled entry | gemm | 1.00994× | 0.981× to 1.030× |
| Compiled entry | atax | 0.99995× | 0.907× to 1.108× |
| Compiled entry | deriche | 0.98832× | 0.967× to 1.026× |
| Compiled entry | seidel-2d | 0.98598× | 0.964× to 0.989× |
| Compiled entry | mvt | 0.96405× | 0.866× to 1.036× |
