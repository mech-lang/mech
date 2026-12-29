# Paired stream advances in ordered map folds

Keep published c41c965ef0. All six primary Backprop speedup intervals are below zero. Stock and large losses also appear at fixed entry placements. Matching the hottest update loop address reproduces both small and large losses, with inconclusive stock comparisons. Holdout remained frozen.

Compared c41c965ef0 and 75bba4afdd against strict Clang 23.1.4 C on Apple M3.
Each size and boundary uses 48 balanced matched blocks. The fixed-entry and fixed-loop comparisons have separate schedules and intervals.

The little-endian AArch64 ordered map keeps the existing four-cell prefix. Each varying input uses a paired load and the output uses a paired store. Those instructions advance their I64 stream pointers and carry the new values through the backedge. The remaining group count replaces the shared byte offset. The admitted layout, loads before same-cell stores, original ordered floating-point operations, and pair and scalar tails stay in force.

Both affected leaves go from 23 to 19 issued instructions per full group. The three effective address additions and separate byte-offset advance disappear into paired writeback and the changed loop condition. The floating operations, two paired reads, and one paired write remain. The hottest update keeps the exact floating-point instruction words.

The checked objects changed for the three Backprop sizes only. The linked placement audit verifies both reached native leaves and every primary and alternate schedule. The nine direct native probes cover negative, zero, in-range and unencodable advances with both original pointers still live, guarding the four moved words and both address results.

Passed 632 focused tests, 46 Cranelift AArch64 tests, and 114 exact publication and recovery comparisons on each tested heap setup. All 30 cases matched C from original and decoded Mech artifacts.

## Backprop measured ratios and layout checks

| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | Fixed entry 0x2e80 | Aligned hot update |
| --- | --- | ---: | ---: | ---: | ---: |
| small | Complete call | 1.022× → 1.031×, -0.8% (-1.3% to -0.1%) | 0.979× → 0.991×, -1.3% (-2.5% to +0.9%) | 1.003× → 1.011×, -0.9% (-3.8% to +1.2%) | 1.043× → 1.050×, -0.6% (-1.0% to -0.1%) |
| small | Compiled entry | 1.010× → 1.026×, -1.5% (-2.2% to -0.7%) | 0.984× → 0.983×, +0.1% (-1.5% to +2.8%) | 0.974× → 0.997×, -2.3% (-3.8% to +0.2%) | 1.029× → 1.045×, -1.5% (-3.0% to -0.7%) |
| stock | Complete call | 1.000× → 1.014×, -1.4% (-2.7% to -0.1%) | 0.986× → 1.007×, -2.0% (-2.8% to -1.0%) | 1.000× → 1.009×, -0.9% (-1.7% to 0.0%) | 0.997× → 1.007×, -1.0% (-2.5% to +0.3%) |
| stock | Compiled entry | 0.986× → 1.003×, -1.7% (-2.8% to -0.8%) | 0.991× → 1.014×, -2.3% (-2.9% to -1.0%) | 0.998× → 1.013×, -1.5% (-2.3% to -0.2%) | 0.996× → 1.005×, -0.9% (-2.0% to +0.3%) |
| large | Complete call | 0.988× → 0.997×, -1.0% (-1.6% to -0.4%) | 0.993× → 1.004×, -1.1% (-1.5% to -0.5%) | 0.998× → 1.009×, -1.1% (-1.4% to -0.8%) | 1.001× → 1.010×, -0.9% (-1.2% to -0.1%) |
| large | Compiled entry | 0.994× → 1.007×, -1.3% (-1.6% to -1.0%) | 0.999× → 1.007×, -0.8% (-1.4% to -0.3%) | 0.994× → 1.004×, -1.0% (-1.5% to -0.7%) | 0.997× → 1.001×, -0.3% (-0.9% to -0.1%) |

## Paired-memory sites in the hottest update

The profiled loop words match the timed executables. These shares count sampled PCs at the two paired loads or paired store during compiled execution.

| Size | Published at both periods | Trial at both periods |
| --- | ---: | ---: |
| small | 5.24% / 4.84% | 8.24% / 8.43% |
| stock | 5.64% / 4.90% | 6.63% / 6.68% |

The entry's recorded frame grows from 4,240 to 4,304 bytes. The sample shares locate the shift around memory operations, while individual instruction latency and the contribution of the surrounding entry remain unresolved.

## Optimization set

Complete call geometric mean 1.117× → 1.119× (-0.2%). Upper 95% bound below 1× in 9/30 → 7/30.
Compiled entry geometric mean 1.191× → 1.197× (-0.5%). Upper 95% bound below 1× in 9/30 → 7/30.
Both boundaries 8/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.006× → 2.039× | -1.6% | 2.406× → 2.432× | -1.1% |
| SpMV CRS, stock | 1.603× → 1.715× | -6.5% | 1.732× → 1.722× | +0.6% |
| SpMV ELLPACK, stock | 1.744× → 1.661× | +5.0% | 1.877× → 1.887× | -0.6% |
| SpMV CRS, small | 1.563× → 1.641× | -4.7% | 1.691× → 1.653× | +2.3% |
| SpMV ELLPACK, small | 1.499× → 1.583× | -5.3% | 1.632× → 1.614× | +1.1% |
| MD KNN, small | 1.478× → 1.507× | -1.9% | 1.280× → 1.272× | +0.6% |
| Radix Sort, small | 1.495× → 1.500× | -0.3% | 1.430× → 1.460× | -2.1% |
| MD Grid, small | 1.454× → 1.408× | +3.3% | 1.523× → 1.465× | +4.0% |
| SpMV ELLPACK, large | 1.381× → 1.370× | +0.8% | 1.443× → 1.519× | -5.0% |
| Stencil 3D, large | 1.353× → 1.340× | +1.0% | 1.309× → 1.334× | -1.9% |
| Radix Sort, large | 1.301× → 1.314× | -1.0% | 1.320× → 1.320× | 0.0% |
| Stencil 2D, large | 1.331× → 1.288× | +3.4% | 1.551× → 1.551× | 0.0% |
| MD Grid, stock | 1.233× → 1.271× | -3.0% | 1.210× → 1.231× | -1.7% |
| Radix Sort, stock | 1.183× → 1.183× | 0.0% | 1.230× → 1.218× | +1.0% |
| Merge Sort, small | 1.164× → 1.151× | +1.1% | 1.083× → 1.074× | +0.9% |
| Needleman–Wunsch, small | 1.166× → 1.118× | +4.3% | 1.375× → 1.394× | -1.4% |
| Stencil 2D, small | 1.079× → 1.098× | -1.8% | 2.333× → 2.388× | -2.3% |
| MD Grid, large | 1.087× → 1.084× | +0.3% | 1.071× → 1.075× | -0.4% |
| Backprop, small | 1.022× → 1.031× | -0.8% | 1.010× → 1.026× | -1.5% |
| Backprop, stock | 1.000× → 1.014× | -1.4% | 0.986× → 1.003× | -1.7% |
| Backprop, large | 0.988× → 0.997× | -1.0% | 0.994× → 1.007× | -1.3% |
| Stencil 3D, small | 0.953× → 0.977× | -2.4% | 1.284× → 1.432× | -10.4% |
| SpMV CRS, large | 1.044× → 0.927× | +12.6% | 1.293× → 1.243× | +4.0% |
| MD KNN, large | 0.867× → 0.891× ✓ | -2.6% | 0.787× → 0.800× ✓ | -1.6% |
| Merge Sort, stock | 0.851× → 0.855× ✓ | -0.5% | 0.825× → 0.814× ✓ | +1.3% |
| MD KNN, stock | 0.820× → 0.828× ✓ | -0.9% | 0.952× → 0.952× ✓ | 0.0% |
| Merge Sort, large | 0.787× → 0.785× ✓ | +0.2% | 0.764× → 0.763× ✓ | 0.0% |
| Stencil 3D, stock | 0.742× → 0.745× ✓ | -0.4% | 0.696× → 0.690× ✓ | +1.0% |
| Needleman–Wunsch, stock | 0.559× → 0.552× ✓ | +1.2% | 0.598× → 0.590× ✓ | +1.4% |
| Needleman–Wunsch, large | 0.438× → 0.440× ✓ | -0.6% | 0.455× → 0.455× ✓ | +0.1% |
