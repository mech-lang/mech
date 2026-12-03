# Complete-call and compiled-entry PolyBench timings

The optimization set selected lowering closed scalar comprehensions into exact private result banks with grouped projection precedence. The independent holdout ran after PR #1001 commit `21434cbcad` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were correlation, deriche, durbin. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 3 original Objects and 3 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 3 programs and prepared executables for 3.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `9cfb2610834d08d89071b5b2bb3f980db485a1b2`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.409× | 1.378× | +2.25% | -1.77% to +5.02% |
| Optimization | Compiled entry | 15/15 | 1.446× | 1.434× | +0.82% | -0.62% to +2.42% |
| Holdout | Complete call | 15/15 | 5.539× | 5.545× | -0.12% | -2.21% to +1.69% |
| Holdout | Compiled entry | 15/15 | 5.473× | 5.383× | +1.68% | -0.43% to +3.93% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 4/15 | nussinov (0.954×), doitgen (0.845×), gemm (0.844×), covariance (0.776×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 3/15 | gemm (0.945×), nussinov (0.921×), doitgen (0.729×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.981× | 4.084× | -2.51% | 4.091× | 3.995× | +2.41% |
| mvt | 2.384× | 2.230× | +6.89% | 1.387× | 1.322× | +4.92% |
| deriche | 2.261× | 2.216× | +2.04% | 2.284× | 2.240× | +1.96% |
| 3mm | 2.297× | 1.593× | +44.21% | 1.908× | 1.840× | +3.65% |
| cholesky | 1.523× | 1.543× | -1.30% | 1.419× | 1.400× | +1.34% |
| atax | 1.400× | 1.507× | -7.09% | 1.701× | 1.683× | +1.02% |
| durbin | 1.533× | 1.413× | +8.44% | 1.734× | 1.667× | +4.01% |
| correlation | 1.353× | 1.370× | -1.25% | 1.453× | 1.507× | -3.59% |
| 2mm | 1.404× | 1.346× | +4.30% | 2.180× | 2.241× | -2.68% |
| bicg | 1.151× | 1.163× | -1.01% | 1.153× | 1.139× | +1.26% |
| seidel-2d | 1.023× | 1.029× | -0.58% | 1.026× | 1.028× | -0.14% |
| nussinov | 0.970× | 0.954× | +1.75% | 0.880× | 0.921× | -4.44% |
| doitgen | 0.774× | 0.845× | -8.47% | 0.757× | 0.729× | +3.82% |
| gemm | 0.819× | 0.844× | -2.97% | 0.975× | 0.945× | +3.13% |
| covariance | 0.776× | 0.776× | +0.00% | 1.005× | 1.043× | -3.64% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 27.383× | 22.745× | +20.39% | 28.242× | 23.585× | +19.75% |
| ludcmp | 24.703× | 20.739× | +19.11% | 27.674× | 22.688× | +21.97% |
| adi | 20.575× | 20.286× | +1.43% | 20.321× | 20.624× | -1.47% |
| jacobi-2d | 15.165× | 15.496× | -2.14% | 14.460× | 14.441× | +0.13% |
| jacobi-1d | 11.067× | 11.718× | -5.55% | 9.193× | 9.375× | -1.95% |
| heat-3d | 10.279× | 10.050× | +2.28% | 10.337× | 10.122× | +2.12% |
| floyd-warshall | 7.495× | 8.616× | -13.01% | 8.131× | 7.699× | +5.61% |
| fdtd-2d | 7.471× | 7.531× | -0.80% | 7.185× | 7.351× | -2.27% |
| gemver | 3.703× | 3.869× | -4.30% | 3.549× | 3.634× | -2.34% |
| symm | 1.900× | 2.141× | -11.27% | 1.494× | 1.787× | -16.41% |
| gesummv | 1.958× | 2.043× | -4.15% | 2.167× | 2.185× | -0.83% |
| syr2k | 1.806× | 1.845× | -2.08% | 1.710× | 1.713× | -0.19% |
| trmm | 1.724× | 1.646× | +4.77% | 1.682× | 1.616× | +4.09% |
| trisolv | 1.606× | 1.620× | -0.83% | 2.000× | 2.020× | -0.99% |
| syrk | 1.529× | 1.529× | -0.01% | 1.407× | 1.360× | +3.47% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Payload work in the changed holdout programs

These are untimed invocations from compact-entry qualification. The counters cover payload requests, bytes requested, and copies attributed to the heap. Original and decoded Objects agree on the counters.

| Program | Previous requests | Current requests | Previous bytes requested | Current bytes requested | Heap copies before | Heap copies after |
|---|---:|---:|---:|---:|---:|---:|
| lu | 1,960 | 1,960 | 3,187,200 | 2,880,000 | 1,164,800 | 1,164,800 |
| ludcmp | 1,962 | 1,962 | 3,187,840 | 2,880,640 | 1,165,440 | 1,165,440 |
| adi | 1,620 | 1,620 | 5,062,400 | 5,062,400 | 0 | 0 |
| jacobi-2d | 40 | 40 | 288,000 | 288,000 | 0 | 0 |
| jacobi-1d | 40 | 40 | 10,240 | 9,600 | 0 | 0 |
| heat-3d | 40 | 40 | 320,000 | 320,000 | 0 | 0 |
| floyd-warshall | 60 | 60 | 1,728,000 | 1,728,000 | 0 | 0 |
| fdtd-2d | 41 | 41 | 196,800 | 196,800 | 0 | 0 |
| symm | 5 | 5 | 22,400 | 22,400 | 0 | 0 |
| syr2k | 10 | 10 | 67,200 | 67,200 | 0 | 0 |
| trmm | 3 | 3 | 12,800 | 12,800 | 0 | 0 |
| syrk | 6 | 6 | 40,800 | 40,800 | 0 | 0 |

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.488× | 1.550× | -4.01% |
| 3mm | 1.350× | 1.325× | +1.84% |
| doitgen | 0.676× | 0.676× | +0.00% |
| gemm | 0.647× | 0.652× | -0.74% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | doitgen (0.676×), gemm (0.652×) |
| Holdout | 0/15 | — | — | No direct measurement |
