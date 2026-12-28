# Complete-call and compiled-entry PolyBench timings

The original optimization set reached **15/15 below strict C on complete calls** and **15/15 on compiled entry** in the same nine pooled comparisons. Each sweep times the previous compiler, current compiler and strict C anew. A win uses the unrounded Mech/C ratio below 1.0. The original holdout followed publication of the timing freeze.

The 95% Mech/C intervals include parity for 2mm (compiled entry).

The optimization set selected the source-order interleaved row layout and explicit AArch64 lane load. The fixed holdout ran after PR #1001 commit `2a4e48cf7a` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. Both compiler arms use the same host source and frozen C controls. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The compiler places the sole-use intermediate in private SIMD row pairs and lowers two checked producer coefficients directly into register lanes. The consumer restores row-major output in the paired epilogue stores. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Deriche and Gram–Schmidt matched comparisons](../component-complete-call-parity/README.md)

## Nine matched optimization sweeps

The pooled estimate is the geometric mean of each sweep’s ratio of medians. Each sweep uses 24 fresh triples with an independent balanced schedule. Both compiler arms and the C controls are identical across the nine sweeps. The holdout is scored independently after the freeze.

| Boundary | Old Mech/C | New Mech/C | Speedup | Old parity wins | New parity wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.8122× | 0.8116× | +0.07% | 15/15 | 15/15 |
| Compiled entry | 0.8526× | 0.8511× | +0.18% | 14/15 | 15/15 |

| Benchmark | Previous complete / C | New complete / C | Speedup | Previous entry / C | New entry / C | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| seidel-2d | 0.9908× | 0.9938× | -0.31% | 0.9881× | 0.9875× | +0.06% |
| gramschmidt | 0.9539× | 0.9480× | +0.63% | 0.9447× | 0.9548× | -1.06% |
| mvt | 0.9421× | 0.9438× | -0.17% | 0.7414× | 0.7176× | +3.31% |
| deriche | 0.9316× | 0.9320× | -0.04% | 0.9265× | 0.9286× | -0.22% |
| cholesky | 0.9362× | 0.9221× | +1.53% | 0.8601× | 0.8575× | +0.30% |
| correlation | 0.9160× | 0.9140× | +0.22% | 0.9252× | 0.9267× | -0.17% |
| nussinov | 0.8901× | 0.8993× | -1.03% | 0.8695× | 0.8720× | -0.28% |
| durbin | 0.8703× | 0.8735× | -0.36% | 0.9563× | 0.9708× | -1.49% |
| 2mm | 0.8330× | 0.8318× | +0.15% | 1.0069× | 0.9869× | +2.02% |
| doitgen | 0.8067× | 0.8155× | -1.09% | 0.7310× | 0.7324× | -0.20% |
| 3mm | 0.7230× | 0.7123× | +1.51% | 0.9751× | 0.9722× | +0.29% |
| atax | 0.7048× | 0.7051× | -0.04% | 0.8646× | 0.8676× | -0.35% |
| gemm | 0.6629× | 0.6523× | +1.63% | 0.6186× | 0.6169× | +0.28% |
| covariance | 0.6460× | 0.6516× | -0.86% | 0.8929× | 0.8953× | -0.26% |
| bicg | 0.5460× | 0.5500× | -0.72% | 0.6287× | 0.6253× | +0.54% |

Absolute intervals for all fifteen programs appear in pooled-optimization.json. All original and decoded benchmark sources use their existing compact timing and correctness boundaries.

The preceding nine-sweep result was 15/15 on complete calls and 14/15 on compiled entry. The 2mm entry measured 1.012× C. The private row layout and explicit lane-load source qualified on both clocks before the new nine-sweep plan was locked. The new estimate uses those nine planned sweeps. [Previous measurements](qualification/preceding-nine-sweep-results.json) · [Planned confirmation](qualification/precision-plan.json)

## Compiler work and qualification

The exact borrowed-product path combines cell-count and axis differences before its geometry rejection branch. In 2mm the path through the reservation call uses 61 instructions, down from 67, with both comparison Boolean materializations removed. Both original and decoded builds match the previous output bits, including changed axes at the same count and refusal. [Geometry check work](qualification/2mm-combined-geometry-work.json) · [Alternate shape](qualification/2mm-combined-alternate-geometry-witnesses.json)

The compiler places two independent producer rows in the same SIMD vectors while the intermediate remains private. The consumer loads both row coefficients together and preserves the source operand order. The final paired stores restore row-major layout. On 2mm, the explicit AArch64 lane load removes both producer register moves per term and the reached product has no NaN replay check. Its prepared symbol shrinks from 3,216 to 1,904 bytes. [Reached machine code](qualification/2mm-interleaved-row-lane-work.json) · [Matched focused timings](qualification/focused-estimates.json)

The shared matrix-vector entry verifies the configured matrix shape and exposes that geometry to the planner. On MVT, the prepared entry shrinks from 3,900 to 3,632 bytes and uses 16 fewer stack bytes. Other shapes use the existing typed native code. [Fixed geometry and code size](qualification/mvt-guarded-geometry.json) · [Changed geometry and checked outputs](qualification/mvt-alternate-geometry-witnesses.json)

A separate AArch64 schedule-selection trial ranked legal shared matrix-vector tiles using estimated load/store and loop costs, register demand, and code size. The MVT entry shrank from 3,632 to 1,712 bytes. In four matched comparisons its complete-call ratio rose from 0.909× to 0.968× C, a −6.08% speedup. The pushed release uses the faster measured emission. [Emitted sizes](qualification/mvt-costed-schedule-size.json) · [Matched timings](qualification/mvt-costed-schedule-timings.json)

The exact borrowed product tiles read the reused left coefficient directly from its register lane. Across both products in 2mm, 640 separate vector broadcasts disappear per call. The positive-zero seeds, original addition sequence and separate rounded products remain. Before committing a private pair of rows, the compiled code checks that the completed consumer sums are ordered. A NaN causes both products to replay in source operand order into the same private banks. [Machine-code work](qualification/2mm-indexed-reductions.json) · [Matched focused comparisons](qualification/focused-estimates.json)

The Deriche generator computes each pair directly in its private collection write. Its two traversals avoid 4,096 intermediate vector stores and the 4,096 matching vector loads per call. The ordered arithmetic and checked source replay follow the established compact path. [Generator work](qualification/deriche-pointwise-publication-work.json) · [Prior five-sweep results](qualification/previous-compiler-full-results.json)

All 30 programs passed original and decoded output qualification. The two product shapes cover signed zeros, distinct quiet and signaling NaNs, rounding, changed geometry, occupied owner storage, bounded backing and denial. A separate product-chain witness checks a matrix producer epilogue against an independent ordered calculation. Deriche's synthetic shared-seed fixture produced the same pre-existing verifier error on both compilers. [Primary product witness](qualification/2mm-edge-results.json) · [Alternate geometry](qualification/2mm-alternate-shape-results.json) · [Producer epilogue](qualification/product-producer-bias-results.json) · [Generator witnesses](qualification/deriche-checked-boundaries.json) · [Scope and worker fingerprints](qualification/full-scope.json)

## First optimization sweep and frozen holdout

Compiler commit `7080d46c13e355723d49977fe9af159bed9253a0`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.814× | 0.814× | -0.04% | -1.33% to +1.90% |
| Optimization | Compiled entry | 15/15 | 0.855× | 0.846× | +1.06% | -1.17% to +2.96% |
| Holdout | Complete call | 15/15 | 5.542× | 5.536× | +0.12% | -2.09% to +2.27% |
| Holdout | Compiled entry | 15/15 | 5.459× | 5.491× | -0.58% | -3.43% to +1.40% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

### Programs faster than C in this sweep

These counts use one sweep per set. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 15/15 | 15/15 | seidel-2d (0.993×), gramschmidt (0.942×), deriche (0.936×), nussinov (0.933×), correlation (0.931×), cholesky (0.916×), mvt (0.914×), durbin (0.878×), 2mm (0.842×), doitgen (0.793×), atax (0.725×), 3mm (0.721×), gemm (0.647×), covariance (0.634×), bicg (0.569×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 13/15 | 14/15 | seidel-2d (0.986×), 2mm (0.976×), durbin (0.968×), deriche (0.949×), gramschmidt (0.946×), covariance (0.924×), nussinov (0.906×), correlation (0.903×), atax (0.828×), cholesky (0.824×), doitgen (0.719×), mvt (0.694×), gemm (0.630×), bicg (0.600×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

### Optimization in the first sweep

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| seidel-2d | 0.993× | 0.993× | +0.02% | 0.987× | 0.986× | +0.10% |
| gramschmidt | 0.948× | 0.942× | +0.59% | 0.940× | 0.946× | -0.64% |
| deriche | 0.932× | 0.936× | -0.46% | 0.934× | 0.949× | -1.56% |
| nussinov | 0.891× | 0.933× | -4.50% | 0.895× | 0.906× | -1.23% |
| correlation | 0.922× | 0.931× | -0.94% | 0.893× | 0.903× | -1.07% |
| cholesky | 0.923× | 0.916× | +0.72% | 0.850× | 0.824× | +3.08% |
| mvt | 0.879× | 0.914× | -3.76% | 0.710× | 0.694× | +2.29% |
| durbin | 0.919× | 0.878× | +4.61% | 0.935× | 0.968× | -3.36% |
| 2mm | 0.852× | 0.842× | +1.13% | 1.024× | 0.976× | +4.95% |
| doitgen | 0.811× | 0.793× | +2.29% | 0.726× | 0.719× | +0.94% |
| atax | 0.763× | 0.725× | +5.17% | 0.862× | 0.828× | +4.15% |
| 3mm | 0.686× | 0.721× | -4.82% | 1.009× | 1.000× | +0.88% |
| gemm | 0.657× | 0.647× | +1.53% | 0.615× | 0.630× | -2.38% |
| covariance | 0.637× | 0.634× | +0.48% | 0.934× | 0.924× | +1.02% |
| bicg | 0.558× | 0.569× | -2.06% | 0.657× | 0.600× | +9.54% |

### Frozen holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.221× | 22.317× | -0.43% | 24.081× | 24.313× | -0.96% |
| ludcmp | 21.118× | 21.230× | -0.53% | 23.629× | 23.670× | -0.18% |
| adi | 20.377× | 20.417× | -0.20% | 20.530× | 20.549× | -0.09% |
| jacobi-2d | 15.856× | 15.978× | -0.76% | 14.683× | 14.408× | +1.90% |
| jacobi-1d | 10.963× | 10.779× | +1.70% | 10.099× | 9.918× | +1.83% |
| heat-3d | 9.961× | 9.931× | +0.30% | 10.141× | 9.920× | +2.23% |
| floyd-warshall | 8.689× | 8.686× | +0.04% | 7.696× | 7.546× | +1.98% |
| fdtd-2d | 7.342× | 7.390× | -0.64% | 7.387× | 7.447× | -0.81% |
| gemver | 4.036× | 4.060× | -0.58% | 3.690× | 3.620× | +1.96% |
| trmm | 2.000× | 2.140× | -6.57% | 1.376× | 1.611× | -14.57% |
| gesummv | 1.985× | 1.972× | +0.69% | 2.393× | 2.393× | +0.00% |
| symm | 1.924× | 1.883× | +2.20% | 1.788× | 1.721× | +3.90% |
| syr2k | 1.821× | 1.849× | -1.56% | 1.816× | 1.772× | +2.46% |
| syrk | 1.656× | 1.570× | +5.47% | 1.560× | 1.584× | -1.48% |
| trisolv | 1.455× | 1.411× | +3.10% | 1.854× | 1.958× | -5.31% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.221× | 1.221× | +0.00% |
| 3mm | 1.067× | 1.025× | +4.09% |
| atax | 0.983× | 0.897× | +9.55% |
| doitgen | 0.627× | 0.693× | -9.62% |
| gemm | 0.650× | 0.665× | -2.20% |

### Both-clock wins in the first optimization sweep and the frozen holdout

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 13/15 | 14/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.897×), doitgen (0.693×), gemm (0.665×) |
| Holdout | 0/15 | — | — | No direct measurement |
