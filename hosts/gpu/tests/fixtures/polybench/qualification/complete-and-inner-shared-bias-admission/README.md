# Complete-call and compiled-entry PolyBench timings

The optimization set selected shared geometry admission for two factor columns and two bias columns. The fixed holdout ran after PR #1001 commit `d23ab566e2` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The column-admission change affects mvt. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The selected MVT entry reuses the admitted matrix extent to validate four input columns. Four checked dimension multiplies and 32 reached comparisons disappear before allocation. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-shared-bias-admission/README.md)

Compiler commit `ed1ecdd3753fd6b74968c495da437ddc13a4f92c`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.983× | 0.971× | +1.28% | -1.63% to +4.11% |
| Optimization | Compiled entry | 15/15 | 0.994× | 0.998× | -0.37% | -2.75% to +1.34% |
| Holdout | Complete call | 15/15 | 5.511× | 5.504× | +0.13% | -0.85% to +1.64% |
| Holdout | Compiled entry | 15/15 | 5.549× | 5.538× | +0.21% | -1.10% to +2.05% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 10/15 | cholesky (<1.000×), deriche (0.999×), seidel-2d (0.996×), correlation (0.944×), nussinov (0.903×), atax (0.850×), gemm (0.823×), doitgen (0.795×), covariance (0.658×), bicg (0.616×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 9/15 | seidel-2d (0.990×), deriche (0.987×), mvt (0.966×), correlation (0.895×), covariance (0.893×), cholesky (0.859×), nussinov (0.850×), doitgen (0.712×), bicg (0.605×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 2mm | 1.476× | 1.638× | -9.88% | 1.738× | 1.763× | -1.41% |
| gramschmidt | 1.345× | 1.363× | -1.31% | 1.222× | 1.287× | -5.11% |
| mvt | 1.282× | 1.225× | +4.65% | 0.931× | 0.966× | -3.56% |
| durbin | 1.143× | 1.182× | -3.27% | 1.291× | 1.258× | +2.58% |
| 3mm | 1.291× | 1.037× | +24.53% | 1.252× | 1.309× | -4.34% |
| cholesky | 0.997× | 1.000× | -0.34% | 0.868× | 0.859× | +1.08% |
| deriche | 1.005× | 0.999× | +0.57% | 0.982× | 0.987× | -0.44% |
| seidel-2d | 0.998× | 0.996× | +0.22% | 0.988× | 0.990× | -0.18% |
| correlation | 0.914× | 0.944× | -3.17% | 0.948× | 0.895× | +5.85% |
| nussinov | 0.874× | 0.903× | -3.23% | 0.859× | 0.850× | +1.05% |
| atax | 0.925× | 0.850× | +8.82% | 1.017× | 1.085× | -6.30% |
| gemm | 0.798× | 0.823× | -2.97% | 0.935× | 1.010× | -7.40% |
| doitgen | 0.831× | 0.795× | +4.53% | 0.767× | 0.712× | +7.66% |
| covariance | 0.671× | 0.658× | +1.96% | 0.888× | 0.893× | -0.52% |
| bicg | 0.628× | 0.616× | +1.90% | 0.648× | 0.605× | +7.04% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.780× | 22.696× | +0.37% | 24.090× | 23.919× | +0.72% |
| adi | 20.210× | 20.492× | -1.38% | 20.164× | 20.502× | -1.65% |
| ludcmp | 20.596× | 20.365× | +1.13% | 23.395× | 23.496× | -0.43% |
| jacobi-2d | 15.563× | 15.685× | -0.78% | 14.396× | 14.374× | +0.15% |
| jacobi-1d | 10.350× | 10.668× | -2.98% | 10.535× | 10.686× | -1.41% |
| heat-3d | 9.905× | 9.998× | -0.93% | 10.013× | 9.936× | +0.78% |
| floyd-warshall | 8.662× | 8.697× | -0.40% | 7.693× | 7.705× | -0.15% |
| fdtd-2d | 7.325× | 7.280× | +0.62% | 7.390× | 7.348× | +0.58% |
| gemver | 4.087× | 4.074× | +0.31% | 3.435× | 3.364× | +2.11% |
| symm | 1.940× | 1.946× | -0.30% | 1.810× | 1.782× | +1.62% |
| gesummv | 1.974× | 1.934× | +2.07% | 2.771× | 2.704× | +2.48% |
| trmm | 2.015× | 1.924× | +4.72% | 1.637× | 1.530× | +7.01% |
| syr2k | 1.784× | 1.794× | -0.54% | 1.725× | 1.750× | -1.43% |
| trisolv | 1.594× | 1.623× | -1.76% | 1.960× | 2.040× | -3.93% |
| syrk | 1.527× | 1.496× | +2.06% | 1.555× | 1.601× | -2.87% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.536× | 1.499× | +2.46% |
| 3mm | 1.150× | 1.158× | -0.73% |
| atax | 0.881× | 0.864× | +1.93% |
| doitgen | 0.683× | 0.704× | -2.94% |
| gemm | 0.648× | 0.633× | +2.27% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.864×), doitgen (0.704×), gemm (0.633×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | 3mm | 1.03651× | 0.921× to 1.124× |
| Complete call | cholesky | 0.99992× | 0.939× to 1.069× |
| Complete call | deriche | 0.99928× | 0.972× to 1.019× |
| Complete call | seidel-2d | 0.99585× | 0.992× to 1.014× |
| Compiled entry | gemm | 1.01009× | 0.971× to 1.085× |
| Compiled entry | seidel-2d | 0.98991× | 0.988× to 1.014× |
| Compiled entry | deriche | 0.98685× | 0.975× to 0.999× |
| Compiled entry | mvt | 0.96552× | 0.877× to 1.036× |
