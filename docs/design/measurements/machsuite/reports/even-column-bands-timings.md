# Once-per-product shape checks for four-row dot bands

Selected before holdout for the small local Backprop gain. Every primary effect interval includes zero. Small entry improved at one fixed placement and the exploratory comparison across all three layouts supports the small complete-call gain. The seven broader test failures reproduce on the accepted parent.

Compared a1917dacaa and 0612dbb189 against strict Clang 23.1.4 on Apple M3. Each case and boundary uses 48 matched blocks. Only the three Backprop workers changed. All 30 cases checked original and decoded outputs. The direct leaf test passed among 630 focused cases. The broader suite recorded 1,816 passes, seven failures and eight ignored tests. 7 of those failures reproduce on the accepted compiler and candidate. The linked checks passed 114 replay and 114 publication cases.

The compiled function dispatches positive even contractions once before the band loop. Zero and odd counts reach the original checked dot schedule. The root instructions are identical in the emitted objects and both leaf frames stay at 16 bytes. The exact leaves grow from 252 to 424 bytes.

## Reached work in one product

| Rows × terms | Extent branches | All branches | Reached instructions | Multiply and ordered add counts each |
| --- | ---: | ---: | ---: | ---: |
| 64×64 | 32 → 1 | 576 → 529 | 11,016 → 10,973 | 4,096 |
| 64×13 | 32 → 33 | 160 → 162 | 2,504 → 2,510 | 832 |
| 64×3 | 32 → 33 | 80 → 82 | 824 → 830 | 192 |
| 4×0 | 2 → 3 | 4 → 6 | 23 → 29 | 0 |

The instruction trace accounts for every reached input address and output store in each tested shape. The linked tests check the resulting bits, including short extents, empty inputs, exact accumulation, and the existing allocation and publication rules.

## Backprop ratios

| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stock | Complete call | 1.011× → 1.015×, -0.3% (-0.7% to +0.1%) | 1.014× → 1.008×, +0.6% (-0.1% to +1.2%) | 1.000× → 1.005×, -0.5% (-1.5% to +1.1%) |
| stock | Compiled entry | 1.010× → 1.010×, 0.0% (-0.7% to +0.5%) | 1.014× → 1.014×, 0.0% (-0.8% to +0.8%) | 1.013× → 1.012×, +0.2% (-0.6% to +1.4%) |
| small | Complete call | 1.036× → 1.014×, +2.2% (-0.4% to +3.8%) | 1.030× → 1.026×, +0.3% (-2.0% to +1.9%) | 1.036× → 1.005×, +3.1% (-0.1% to +3.9%) |
| small | Compiled entry | 1.035× → 1.031×, +0.3% (-1.1% to +1.4%) | 1.005× → 0.996×, +0.9% (-1.7% to +3.0%) | 1.014× → 0.997×, +1.7% (+0.3% to +3.5%) |
| large | Complete call | 1.011× → 1.012×, -0.1% (-0.4% to +0.4%) | 1.007× → 1.007×, 0.0% (-0.5% to +0.5%) | 1.013× → 1.010×, +0.3% (-0.1% to +0.8%) |
| large | Compiled entry | 1.008× → 1.008×, -0.1% (-0.5% to +0.3%) | 1.008× → 1.007×, +0.1% (-0.3% to +0.7%) | 1.009× → 1.009×, 0.0% (-0.4% to +0.4%) |

Both revisions have the exact same entry addresses in the 18 linked comparisons. The native leaf starts match in 18/18 and its numerical words match each compiler's object.

## Exploratory comparison across layouts

The summary gives equal weight to the three measured layouts, including the primary link. It resamples the matched blocks independently within each layout. The primary results above still determine absolute Mech/C ratios and strict parity counts.

| Size | Complete-call speedup and 95% interval | Compiled-entry speedup and 95% interval |
| --- | ---: | ---: |
| small | +1.9% (+0.1% to +2.6%) | +1.0% (-0.1% to +2.0%) |
| stock | -0.1% (-0.5% to +0.5%) | +0.1% (-0.4% to +0.6%) |
| large | +0.1% (-0.2% to +0.3%) | 0.0% (-0.2% to +0.3%) |

## All 30 optimization cases

Complete call geometric mean 1.152× → 1.148× (+0.4%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.153× → 1.165× (-1.1%). Upper 95% bound below 1× in 7/30 → 7/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.377× → 2.476× | -4.0% | 1.471× → 1.549× | -5.1% |
| Stencil 2D, stock | 2.006× → 2.063× | -2.8% | 2.299× → 2.339× | -1.7% |
| SpMV CRS, stock | 2.151× → 1.841× | +16.9% | 1.255× → 1.296× | -3.1% |
| SpMV ELLPACK, small | 1.629× → 1.671× | -2.5% | 1.732× → 1.697× | +2.1% |
| MD Grid, small | 1.665× → 1.616× | +3.0% | 1.431× → 1.466× | -2.3% |
| SpMV CRS, small | 1.688× → 1.610× | +4.8% | 1.611× → 1.556× | +3.5% |
| MD KNN, small | 1.499× → 1.522× | -1.5% | 1.178× → 1.318× | -10.6% |
| Radix Sort, small | 1.480× → 1.459× | +1.4% | 1.443× → 1.466× | -1.5% |
| SpMV ELLPACK, large | 1.359× → 1.375× | -1.2% | 1.444× → 1.481× | -2.5% |
| Stencil 3D, large | 1.335× → 1.308× | +2.1% | 1.283× → 1.309× | -2.0% |
| Radix Sort, large | 1.296× → 1.297× | 0.0% | 1.317× → 1.328× | -0.8% |
| MD Grid, stock | 1.270× → 1.292× | -1.8% | 1.214× → 1.253× | -3.1% |
| Stencil 2D, large | 1.289× → 1.289× | 0.0% | 1.513× → 1.521× | -0.6% |
| Needleman–Wunsch, small | 1.175× → 1.231× | -4.5% | 1.344× → 1.344× | 0.0% |
| SpMV CRS, large | 1.264× → 1.196× | +5.7% | 1.373× → 1.338× | +2.6% |
| Radix Sort, stock | 1.179× → 1.185× | -0.5% | 1.222× → 1.221× | +0.1% |
| Merge Sort, small | 1.180× → 1.180× | 0.0% | 1.102× → 1.102× | 0.0% |
| MD Grid, large | 1.045× → 1.046× | 0.0% | 1.037× → 1.080× | -4.0% |
| Backprop, stock | 1.011× → 1.015× | -0.3% | 1.010× → 1.010× | 0.0% |
| Backprop, small | 1.036× → 1.014× | +2.2% | 1.035× → 1.031× | +0.3% |
| Backprop, large | 1.011× → 1.012× | -0.1% | 1.008× → 1.008× | -0.1% |
| Stencil 2D, small | 1.019× → 1.000× | +1.9% | 2.277× → 2.112× | +7.8% |
| MD KNN, stock | 0.903× → 0.903× ✓ | 0.0% | 0.925× → 0.936× ✓ | -1.2% |
| Stencil 3D, small | 0.877× → 0.885× ✓ | -0.9% | 1.132× → 1.184× | -4.5% |
| Merge Sort, stock | 0.835× → 0.844× ✓ | -1.1% | 0.817× → 0.821× ✓ | -0.4% |
| MD KNN, large | 0.819× → 0.840× ✓ | -2.5% | 0.725× → 0.724× ✓ | +0.1% |
| Merge Sort, large | 0.780× → 0.780× ✓ | 0.0% | 0.778× → 0.779× ✓ | -0.2% |
| Stencil 3D, stock | 0.736× → 0.744× ✓ | -1.1% | 0.677× → 0.689× ✓ | -1.7% |
| Needleman–Wunsch, stock | 0.542× → 0.542× ✓ | +0.1% | 0.606× → 0.611× ✓ | -0.8% |
| Needleman–Wunsch, large | 0.445× → 0.448× ✓ | -0.7% | 0.455× → 0.457× ✓ | -0.5% |

## Frozen holdout

Complete call geometric mean 3.186× → 3.172× (+0.5%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.132× → 3.102× (+1.0%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.509× → 9.552× | -0.5% | 9.113× → 9.209× | -1.0% |
| AES | 8.388× → 8.472× | -1.0% | 9.266× → 9.333× | -0.7% |
| Viterbi | 8.300× → 8.255× | +0.5% | 8.295× → 8.232× | +0.8% |
| FFT Transpose | 6.407× → 6.333× | +1.2% | 6.261× → 6.291× | -0.5% |
| BFS Queue | 2.933× → 2.829× | +3.7% | 2.741× → 2.540× | +7.9% |
| GEMM Blocked | 2.414× → 2.420× | -0.2% | 2.312× → 2.289× | +1.0% |
| BFS Bulk | 2.363× → 2.345× | +0.8% | 2.247× → 2.229× | +0.8% |
| KMP | 1.748× → 1.750× | -0.1% | 1.710× → 1.706× | +0.3% |
| GEMM Cubic | 0.273× → 0.273× ✓ | -0.2% | 0.271× → 0.270× ✓ | +0.4% |
