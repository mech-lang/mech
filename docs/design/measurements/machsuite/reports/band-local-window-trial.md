# MachSuite window-band packing experiment

The matched comparison uses `884206a66c` and `c3fc08c5b9` against strict Clang 23.1.4 C on Apple M3.

The stock case regressed at both timing boundaries at all three placements. Every large-case speedup interval includes zero. Restore the published compiler and retain the trial evidence.

The 30 optimization cases used all 48 scheduled matched blocks. The stock and large Stencil 2D executables changed. All 628 release tests, 1,818 independent signed-window checks, and 1,544 linked checks passed. Holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.211× | 1.217× | -0.5% | 7/30 |
| Compiled entry | 1.285× | 1.294× | -0.7% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.568× → 2.284× | +12.4% | 2.918× → 2.979× | -2.1% |
| Stencil 2D, stock | 1.994× → 2.163× | -7.8% | 2.552× → 2.741× | -6.9% |
| SpMV CRS, stock | 1.717× → 1.701× | +1.0% | 1.196× → 1.255× | -4.7% |
| MD Grid, small | 1.717× → 1.671× | +2.7% | 1.681× → 1.692× | -0.7% |
| SpMV ELLPACK, small | 1.719× → 1.663× | +3.3% | 1.589× → 1.643× | -3.3% |
| MD KNN, small | 1.607× → 1.557× | +3.2% | 1.331× → 1.300× | +2.4% |
| Needleman–Wunsch, small | 1.543× → 1.538× | +0.3% | 1.716× → 1.741× | -1.4% |
| SpMV CRS, small | 1.577× → 1.532× | +2.9% | 1.616× → 1.558× | +3.7% |
| Radix Sort, small | 1.469× → 1.468× | +0.1% | 1.458× → 1.467× | -0.6% |
| MD Grid, large | 1.343× → 1.349× | -0.4% | 1.334× → 1.363× | -2.1% |
| MD Grid, stock | 1.340× → 1.338× | +0.2% | 1.308× → 1.410× | -7.2% |
| SpMV ELLPACK, large | 1.247× → 1.336× | -6.6% | 1.421× → 1.337× | +6.3% |
| Radix Sort, large | 1.315× → 1.314× | +0.1% | 1.330× → 1.316× | +1.1% |
| Stencil 3D, large | 1.295× → 1.306× | -0.9% | 1.307× → 1.316× | -0.7% |
| Stencil 2D, large | 1.291× → 1.293× | -0.1% | 1.550× → 1.532× | +1.1% |
| Backprop, large | 1.262× → 1.225× | +3.0% | 1.042× → 1.042× | 0.0% |
| Radix Sort, stock | 1.194× → 1.204× | -0.8% | 1.241× → 1.226× | +1.3% |
| SpMV CRS, large | 1.073× → 1.141× | -6.0% | 1.436× → 1.407× | +2.0% |
| Backprop, small | 1.095× → 1.139× | -3.9% | 1.298× → 1.299× | -0.1% |
| Merge Sort, small | 1.110× → 1.122× | -1.1% | 1.070× → 1.061× | +0.9% |
| Stencil 2D, small | 1.000× → 1.096× | -8.8% | 2.361× → 2.333× | +1.2% |
| Backprop, stock | 1.047× → 1.048× | -0.1% | 1.051× → 1.063× | -1.2% |
| MD KNN, stock | 1.010× → 1.039× | -2.8% | 1.049× → 1.058× | -0.8% |
| MD KNN, large | 0.914× → 0.908× ✓ | +0.7% | 0.868× → 0.881× ✓ | -1.5% |
| Stencil 3D, small | 0.871× → 0.886× ✓ | -1.7% | 1.160× → 1.226× | -5.4% |
| Merge Sort, stock | 0.828× → 0.836× ✓ | -0.9% | 0.832× → 0.833× ✓ | -0.1% |
| Needleman–Wunsch, stock | 0.790× → 0.792× ✓ | -0.2% | 0.890× → 0.886× ✓ | +0.4% |
| Merge Sort, large | 0.785× → 0.784× ✓ | +0.1% | 0.799× → 0.797× ✓ | +0.2% |
| Stencil 3D, stock | 0.726× → 0.726× ✓ | 0.0% | 0.676× → 0.682× ✓ | -1.0% |
| Needleman–Wunsch, large | 0.687× → 0.697× ✓ | -1.5% | 0.798× → 0.814× ✓ | -2.0% |

## Packing and vector work

The compiler checks and packs a band before the SIMD loop consumes it. Bands use an independent stack slot. The preceding path uses the end of private output for the full packed span. The overlapping halo is scanned again at every band boundary. Leaf bytes were verified in both matched workers.

| Size | Bands | Live packed bytes | Checked input cells | Interior instructions per 24 results |
| --- | ---: | ---: | ---: | ---: |
| Stock | 3 | 16,384 → 7,936 | 8,192 → 8,448 | 123 → 122 |
| Large | 10 | 66,306 → 7,482 | 33,153 → 35,475 | 127 → 126 |

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Stock | Complete call | -7.8% (-12.1% to -3.8%) | -7.9% (-11.4% to -4.9%) | -10.0% (-12.8% to -7.0%) |
| Stock | Compiled entry | -6.9% (-10.6% to -5.4%) | -9.2% (-11.5% to -5.2%) | -6.8% (-9.0% to -4.6%) |
| Large | Complete call | -0.1% (-2.2% to +0.8%) | +0.5% (-1.1% to +2.0%) | +2.0% (-0.7% to +3.8%) |
| Large | Compiled entry | +1.1% (-0.8% to +3.6%) | +1.4% (-0.4% to +3.2%) | +1.3% (-1.0% to +2.7%) |
