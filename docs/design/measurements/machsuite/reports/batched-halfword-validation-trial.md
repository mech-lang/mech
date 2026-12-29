# Packed halfword checks across groups

Kept local. Stock and large compiled entry regress on the primary comparison, and large entry still regresses with either inner loop aligned. The trace shows 27% fewer executed stock packing instructions with identical grid and packed bytes. Matched profiles place more of the candidate inside packing, particularly at the dependent stores after the structure loads. The published compiler is 5123c09415. The holdout stayed frozen.

Compared 5123c09415 and 4c967a96f5 with strict Clang 23.1.4 C on Apple M3.
Both timing boundaries use 48 interleaved blocks at each size.
The placement diagnostics have their own fixed schedules and confidence intervals.

All 30 cases matched the C outputs from source and decoded artifacts. 631 focused compiler tests, 37 Cranelift AArch64 tests, 1,544 linked recovery checks and 576 independently checked signed and nonnegative window calls passed.

Four structure loads extract the low and upper halfwords from 32 immutable I64 words. Across up to four groups, SIMD carries the unsigned maximum of the low halfwords and the OR of the upper fields. The branch accepts the batch when the upper fields are zero and every low halfword is within the exact proved limit. A failed check reruns the existing signed scan starting at the current batch, overwriting speculative private stores before any use.

| Size | Packing-loop instructions | Signed-loop instructions | Numerical-loop instructions | Leaf bytes by disassembly |
| --- | ---: | ---: | ---: | ---: |
| large | 46 → 29 | 46 | 109 → 109 | 1880 → 2088 |
| small | 46 → 29 | 46 | 101 → 101 | 1712 → 1920 |
| stock | 46 → 29 | 46 | 105 → 105 | 1740 → 1956 |

## Reached input packing

The interpreter steps the original machine instructions through the input packing check. Both builds read the same I64 words once and write identical I16 words. The arithmetic loop instruction counts stay fixed.

| Size | Read and written bytes | Issued instructions | Trial transfers from SIMD to scalar |
| --- | ---: | ---: | ---: |
| large | 265,224 read, 66,306 written | 47,692 → 34,732 | 259 |
| small | 15,624 read, 3,906 written | 2,839 → 2,078 | 16 |
| stock | 65,536 read, 16,384 written | 11,794 → 8,583 | 64 |

The previous structure-load trial validated every 32 words. The new scan checks at most 128 at once. The published compiler uses saturation and checks once at the end.


## Matched stock machine-code profiles

| Sample group | Previous at 173 / 277 µs | Trial at 173 / 277 µs |
| --- | ---: | ---: |
| Packing phase | 31.1% / 31.9% | 36.3% / 37.8% |
| Paired store in packing | 0.8% / 0.9% | 11.6% / 14.0% |
| Structure load in packing | 0.0% / 0.0% | 6.8% / 6.3% |
| SIMD to scalar in packing | 0.1% / 0.0% | 0.0% / 0.0% |

Both profiled numerical leaves reproduce the exact linked timing instructions. The sample shares locate the remaining packing cost at the loads and their dependent stores. Transfer samples are near zero at both periods.


## Timing and layout diagnostics

| Case | Boundary | Primary Mech/C | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 | Matched arithmetic loop | Matched packing loop |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| large | Complete call | 1.312× → 1.360× | -3.5% (-6.4% to -1.5%) | 1.337× → 1.359× -1.6% (-3.6% to 0.0%) | 1.357× → 1.376× -1.4% (-4.5% to +0.4%) | 1.311× → 1.349× -2.8% (-4.7% to -0.1%) | 1.295× → 1.343× -3.6% (-5.3% to 0.0%) |
| large | Compiled entry | 1.536× → 1.587× | -3.2% (-5.3% to -0.3%) | 1.548× → 1.597× -3.1% (-4.7% to -1.1%) | 1.529× → 1.592× -4.0% (-6.4% to -1.1%) | 1.525× → 1.582× -3.6% (-7.1% to -1.6%) | 1.532× → 1.594× -3.9% (-5.0% to -2.0%) |
| small | Complete call | 1.057× → 1.114× | -5.1% (-12.0% to +3.5%) | 1.089× → 1.189× -8.4% (-15.2% to -4.2%) | 1.108× → 1.109× -0.1% (-6.9% to +3.6%) | 1.038× → 1.179× -12.0% (-19.7% to -6.0%) | 1.038× → 1.170× -11.3% (-18.2% to -5.8%) |
| small | Compiled entry | 2.315× → 2.472× | -6.4% (-14.0% to +3.4%) | 2.458× → 2.515× -2.3% (-11.3% to +5.8%) | 2.500× → 2.389× +4.6% (-1.2% to +14.3%) | 2.525× → 2.419× +4.4% (0.0% to +11.1%) | 2.488× → 2.326× +7.0% (-4.4% to +14.3%) |
| stock | Complete call | 2.149× → 2.182× | -1.5% (-6.5% to +1.5%) | 2.095× → 2.190× -4.3% (-6.9% to -1.5%) | 2.088× → 2.125× -1.8% (-5.1% to +3.0%) | 1.917× → 1.988× -3.6% (-6.5% to +0.3%) | 1.951× → 2.000× -2.4% (-5.4% to -0.9%) |
| stock | Compiled entry | 2.440× → 2.550× | -4.3% (-6.6% to -0.7%) | 2.441× → 2.525× -3.4% (-5.3% to +1.4%) | 2.393× → 2.467× -3.0% (-5.2% to +1.4%) | 2.433× → 2.558× -4.9% (-7.8% to -2.7%) | 2.453× → 2.529× -3.0% (-5.8% to 0.0%) |

## All 30 optimization cases

Complete call geometric mean 1.147× → 1.163× (-1.4%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.170× → 1.171× (-0.1%). Upper 95% bound below 1× in 7/30 → 7/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.467× → 2.619× | -5.8% | 1.610× → 1.600× | +0.6% |
| Stencil 2D, stock | 2.149× → 2.182× | -1.5% | 2.440× → 2.550× | -4.3% |
| SpMV ELLPACK, small | 1.634× → 1.746× | -6.4% | 1.750× → 1.666× | +5.0% |
| SpMV CRS, stock | 1.875× → 1.700× | +10.3% | 1.294× → 1.274× | +1.6% |
| SpMV CRS, small | 1.625× → 1.673× | -2.8% | 1.630× → 1.611× | +1.2% |
| MD Grid, small | 1.536× → 1.581× | -2.8% | 1.428× → 1.364× | +4.7% |
| MD KNN, small | 1.555× → 1.569× | -0.9% | 1.267× → 1.267× | 0.0% |
| SpMV ELLPACK, large | 1.465× → 1.535× | -4.6% | 1.389× → 1.395× | -0.4% |
| Radix Sort, small | 1.481× → 1.483× | -0.1% | 1.460× → 1.471× | -0.7% |
| Stencil 2D, large | 1.312× → 1.360× | -3.5% | 1.536× → 1.587× | -3.2% |
| Stencil 3D, large | 1.322× → 1.328× | -0.4% | 1.292× → 1.307× | -1.1% |
| Radix Sort, large | 1.303× → 1.297× | +0.4% | 1.319× → 1.314× | +0.4% |
| Needleman–Wunsch, small | 1.218× → 1.270× | -4.1% | 1.380× → 1.355× | +1.8% |
| MD Grid, stock | 1.253× → 1.257× | -0.3% | 1.226× → 1.238× | -1.0% |
| SpMV CRS, large | 1.135× → 1.179× | -3.7% | 1.416× → 1.401× | +1.0% |
| Merge Sort, small | 1.162× → 1.159× | +0.3% | 1.091× → 1.067× | +2.3% |
| Radix Sort, stock | 1.158× → 1.154× | +0.4% | 1.208× → 1.206× | +0.2% |
| Stencil 2D, small | 1.057× → 1.114× | -5.1% | 2.315× → 2.472× | -6.4% |
| MD Grid, large | 1.077× → 1.100× | -2.1% | 1.064× → 1.077× | -1.3% |
| Backprop, small | 1.049× → 1.045× | +0.4% | 1.043× → 1.047× | -0.3% |
| Backprop, stock | 1.014× → 1.016× | -0.2% | 1.018× → 1.018× | 0.0% |
| Backprop, large | 1.011× → 1.013× | -0.1% | 1.012× → 1.012× | 0.0% |
| MD KNN, stock | 0.876× → 0.902× ✓ | -3.0% | 0.934× → 0.934× ✓ | 0.0% |
| Stencil 3D, small | 0.851× → 0.851× ✓ | 0.0% | 1.173× → 1.173× | 0.0% |
| MD KNN, large | 0.824× → 0.837× ✓ | -1.6% | 0.732× → 0.730× ✓ | +0.3% |
| Merge Sort, stock | 0.832× → 0.818× ✓ | +1.7% | 0.811× → 0.812× ✓ | -0.2% |
| Merge Sort, large | 0.780× → 0.779× ✓ | +0.1% | 0.775× → 0.771× ✓ | +0.4% |
| Stencil 3D, stock | 0.740× → 0.747× ✓ | -0.9% | 0.677× → 0.689× ✓ | -1.7% |
| Needleman–Wunsch, stock | 0.541× → 0.549× ✓ | -1.5% | 0.599× → 0.599× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.435× → 0.441× ✓ | -1.3% | 0.467× → 0.467× ✓ | 0.0% |
