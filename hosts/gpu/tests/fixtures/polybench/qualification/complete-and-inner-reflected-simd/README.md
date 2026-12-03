# Complete-call and compiled-entry PolyBench timings

The optimization set selected ARM64 register-lane multiplication and pointer-carried reflected SIMD updates. The independent holdout ran after PR #1001 commit `8670cd80e8` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were atax, bicg, durbin, mvt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `749a8e7550891db5f1ba61b0ff9abc7f84a98ab9`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.211× | 1.199× | +0.94% | -3.25% to +4.90% |
| Optimization | Compiled entry | 15/15 | 1.232× | 1.219× | +1.08% | -0.28% to +3.38% |
| Holdout | Complete call | 15/15 | 5.459× | 5.534× | -1.35% | -2.80% to +0.84% |
| Holdout | Compiled entry | 15/15 | 5.506× | 5.450× | +1.03% | -0.54% to +2.47% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 7/15 | 7/15 | deriche (0.999×), seidel-2d (0.993×), correlation (0.975×), nussinov (0.937×), gemm (0.854×), doitgen (0.841×), covariance (0.782×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 5/15 | seidel-2d (0.987×), correlation (0.985×), gemm (0.961×), nussinov (0.875×), doitgen (0.760×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.041× | 3.000× | +1.39% | 2.506× | 2.584× | -3.03% |
| mvt | 2.034× | 2.034× | +0.00% | 1.390× | 1.390× | +0.00% |
| 3mm | 2.193× | 1.844× | +18.97% | 1.901× | 1.677× | +13.30% |
| cholesky | 1.510× | 1.517× | -0.46% | 1.355× | 1.321× | +2.62% |
| 2mm | 1.316× | 1.254× | +4.90% | 2.259× | 2.341× | -3.52% |
| durbin | 1.211× | 1.210× | +0.03% | 1.417× | 1.267× | +11.84% |
| bicg | 1.109× | 1.132× | -2.07% | 1.058× | 1.102× | -3.95% |
| atax | 1.038× | 1.025× | +1.21% | 1.196× | 1.161× | +3.06% |
| deriche | 0.999× | 0.999× | +0.00% | 0.993× | 1.004× | -1.09% |
| seidel-2d | 0.993× | 0.993× | +0.02% | 0.989× | 0.987× | +0.20% |
| correlation | 0.946× | 0.975× | -2.98% | 0.980× | 0.985× | -0.49% |
| nussinov | 0.942× | 0.937× | +0.49% | 0.871× | 0.875× | -0.44% |
| gemm | 0.824× | 0.854× | -3.56% | 1.000× | 0.961× | +4.09% |
| doitgen | 0.841× | 0.841× | +0.00% | 0.746× | 0.760× | -1.87% |
| covariance | 0.766× | 0.782× | -2.07% | 1.005× | 1.033× | -2.72% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.258× | 23.219× | +0.17% | 23.959× | 23.867× | +0.38% |
| ludcmp | 19.899× | 19.949× | -0.25% | 23.028× | 23.048× | -0.09% |
| adi | 20.326× | 19.917× | +2.05% | 20.653× | 20.400× | +1.24% |
| jacobi-2d | 15.810× | 15.802× | +0.05% | 14.617× | 14.357× | +1.82% |
| jacobi-1d | 10.917× | 10.782× | +1.26% | 11.085× | 10.486× | +5.71% |
| heat-3d | 10.034× | 10.043× | -0.10% | 9.948× | 9.987× | -0.38% |
| floyd-warshall | 8.749× | 8.718× | +0.35% | 7.566× | 7.664× | -1.29% |
| fdtd-2d | 7.349× | 7.379× | -0.40% | 7.278× | 7.296× | -0.25% |
| gemver | 3.713× | 3.713× | +0.01% | 3.529× | 3.402× | +3.71% |
| symm | 2.018× | 2.420× | -16.63% | 1.849× | 1.861× | -0.63% |
| gesummv | 1.840× | 1.920× | -4.17% | 2.339× | 2.360× | -0.85% |
| syr2k | 1.853× | 1.850× | +0.17% | 1.732× | 1.710× | +1.28% |
| trisolv | 1.698× | 1.682× | +0.93% | 2.104× | 2.021× | +4.13% |
| syrk | 1.534× | 1.605× | -4.43% | 1.356× | 1.415× | -4.18% |
| trmm | 1.636× | 1.597× | +2.42% | 1.697× | 1.612× | +5.30% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.477× | 1.524× | -3.08% |
| 3mm | 1.299× | 1.276× | +1.85% |
| atax | 1.017× | 0.931× | +9.24% |
| gemm | 0.660× | 0.690× | -4.35% |
| doitgen | 0.664× | 0.664× | +0.00% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 2/5 | 3/5 | atax (0.931×), gemm (0.690×), doitgen (0.664×) |
| Holdout | 0/15 | — | — | No direct measurement |
