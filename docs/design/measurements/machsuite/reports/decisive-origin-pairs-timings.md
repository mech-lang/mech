# MachSuite timings for Mech `8e1d980dc5`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `f07c0d6338` and `8e1d980dc5` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.075× → 1.065× | +0.9% | 14/30 | 1.111× → 1.121× | -0.9% | 13/30 |
| Frozen holdout | 3.271× → 3.254× | +0.5% | 1/9 | 3.300× → 3.300× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.637× → 2.125× | +24.1% | 1.953× → 2.632× | -25.8% |
| Stencil 2D, stock | 2.006× → 1.982× | +1.2% | 2.436× → 2.347× | +3.8% |
| SpMV CRS, small | 1.672× → 1.812× | -7.7% | 1.601× → 1.582× | +1.2% |
| SpMV ELLPACK, small | 1.607× → 1.688× | -4.8% | 1.526× → 1.491× | +2.3% |
| SpMV CRS, stock | 1.765× → 1.637× | +7.9% | 1.557× → 1.481× | +5.1% |
| MD KNN, small | 1.521× → 1.557× | -2.3% | 1.242× → 1.280× | -3.0% |
| MD Grid, small | 1.587× → 1.511× | +5.1% | 1.434× → 1.423× | +0.8% |
| Radix Sort, small | 1.502× → 1.498× | +0.3% | 1.437× → 1.448× | -0.7% |
| Radix Sort, large | 1.293× → 1.324× | -2.3% | 1.324× → 1.325× | 0.0% |
| Stencil 2D, large | 1.301× → 1.305× | -0.3% | 1.517× → 1.527× | -0.7% |
| Needleman–Wunsch, small | 1.287× → 1.267× | +1.6% | 1.382× → 1.394× | -0.9% |
| SpMV CRS, large | 1.193× → 1.231× | -3.1% | 1.379× → 1.554× | -11.3% |
| SpMV ELLPACK, large | 1.217× → 1.206× | +0.9% | 1.948× → 1.810× | +7.6% |
| Radix Sort, stock | 1.183× → 1.172× | +0.9% | 1.219× → 1.212× | +0.6% |
| MD Grid, stock | 1.206× → 1.164× | +3.6% | 1.133× → 1.021× | +11.0% |
| Stencil 2D, small | 1.039× → 1.019× | +1.9% | 2.333× → 2.389× | -2.3% |
| Backprop, small | 0.989× → 0.987× ✓ | +0.2% | 0.979× → 0.980× ✓ | 0.0% |
| MD Grid, large | 0.982× → 0.980× ✓ | +0.1% | 0.966× → 0.966× ✓ | -0.1% |
| Backprop, stock | 0.950× → 0.950× ✓ | +0.1% | 0.948× → 0.947× ✓ | +0.1% |
| Backprop, large | 0.948× → 0.949× ✓ | -0.1% | 0.948× → 0.947× ✓ | +0.2% |
| Stencil 3D, large | 0.951× → 0.943× ✓ | +0.9% | 0.916× → 0.918× ✓ | -0.2% |
| Stencil 3D, small | 0.933× → 0.926× ✓ | +0.8% | 1.197× → 1.263× | -5.2% |
| Merge Sort, small | 0.917× → 0.908× ✓ | +1.0% | 0.793× → 0.808× ✓ | -1.8% |
| MD KNN, large | 0.858× → 0.848× ✓ | +1.3% | 0.809× → 0.812× ✓ | -0.4% |
| MD KNN, stock | 0.808× → 0.806× ✓ | +0.3% | 0.924× → 0.938× ✓ | -1.5% |
| Stencil 3D, stock | 0.583× → 0.594× ✓ | -1.9% | 0.507× → 0.506× ✓ | +0.3% |
| Merge Sort, stock | 0.581× → 0.577× ✓ | +0.7% | 0.549× → 0.555× ✓ | -1.0% |
| Needleman–Wunsch, stock | 0.555× → 0.551× ✓ | +0.8% | 0.595× → 0.593× ✓ | +0.4% |
| Merge Sort, large | 0.510× → 0.512× ✓ | -0.4% | 0.504× → 0.505× ✓ | -0.3% |
| Needleman–Wunsch, large | 0.437× → 0.438× ✓ | -0.2% | 0.457× → 0.456× ✓ | +0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.256× → 11.220× | +0.3% | 15.388× → 15.667× | -1.8% |
| FFT | 9.228× → 9.245× | -0.2% | 9.099× → 9.058× | +0.4% |
| Viterbi | 8.101× → 8.106× | -0.1% | 8.137× → 8.154× | -0.2% |
| FFT Transpose | 6.904× → 6.841× | +0.9% | 6.767× → 6.783× | -0.2% |
| BFS Queue | 2.875× → 2.751× | +4.5% | 2.808× → 2.850× | -1.5% |
| BFS Bulk | 2.387× → 2.391× | -0.2% | 2.197× → 2.137× | +2.8% |
| GEMM Blocked | 2.247× → 2.246× | +0.1% | 2.077× → 2.076× | +0.1% |
| KMP | 1.745× → 1.747× | -0.1% | 1.756× → 1.750× | +0.3% |
| GEMM Cubic | 0.274× → 0.275× ✓ | -0.5% | 0.267× → 0.267× ✓ | +0.1% |

## Compiler evidence

When one pair needs the full guard chain, an independently admitted pair can keep its SIMD arithmetic. Each unresolved pair still tests its original scalar comparisons before division.

A single loop keeps the current range, cursor and sums across consecutive nonempty records. Only an admitted successor loads a new pair of limits. The loop uses the one-based ordinal and a biased base, so both full and mixed groups use the original byte addresses.

The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.

Keep the stock complete-call improvement, 1.165× → 1.118× (+4.20%, 95% +0.03% to +7.88%). Other four-placement intervals include zero. The changed outer group replaces 68, 196 and 582 scalar pairs with packed updates on the three input sizes. The common wide loop also lost its eight stack reloads. These effects are measured together. Large continues to clear both parity bounds. The primary joint count changed only on the byte-identical large Stencil 3D worker.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.587× → 1.511× | +5.1% (-6.7% to +15.9%) | -8.0% (-18.1% to +5.0%) | +0.5% (-9.4% to +7.5%) | +17.0% (+6.9% to +28.8%) | +3.3% (-2.0% to +8.7%) |
| md-grid/small | Compiled entry | 1.434× → 1.423× | +0.8% (-7.2% to +11.0%) | -1.2% (-9.7% to +9.9%) | +5.3% (-2.8% to +17.6%) | +5.7% (-9.5% to +18.4%) | +2.6% (-2.5% to +8.3%) |
| md-grid/stock | Complete call | 1.206× → 1.164× | +3.6% (-0.1% to +13.7%) | +2.0% (-6.6% to +10.8%) | +2.8% (-3.2% to +10.7%) | +8.5% (-3.5% to +14.5%) | +4.2% (0.0% to +7.9%) |
| md-grid/stock | Compiled entry | 1.133× → 1.021× | +11.0% (-2.6% to +13.7%) | +2.7% (-3.9% to +11.7%) | +6.1% (0.0% to +13.0%) | -3.8% (-11.2% to +2.5%) | +3.8% (-0.6% to +6.5%) |
| md-grid/large | Complete call | 0.982× → 0.980× | +0.1% (-0.4% to +0.5%) | +0.2% (-7.7% to +0.6%) | +0.3% (-1.8% to +3.9%) | +1.6% (+0.6% to +2.4%) | +0.6% (-1.5% to +1.6%) |
| md-grid/large | Compiled entry | 0.966× → 0.966× | -0.1% (-0.6% to +0.4%) | +1.1% (+0.2% to +9.9%) | -4.9% (-8.4% to +0.5%) | +1.9% (+1.5% to +11.1%) | -0.5% (-1.5% to +3.2%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.603× | 1.553× | +3.3% (-2.0% to +8.7%) | 1.6145× |
| md-grid/small | Compiled entry | 1.477× | 1.439× | +2.6% (-2.5% to +8.3%) | 1.4958× |
| md-grid/stock | Complete call | 1.165× | 1.118× | +4.2% (0.0% to +7.9%) | 1.1510× |
| md-grid/stock | Compiled entry | 1.121× | 1.080× | +3.8% (-0.6% to +6.5%) | 1.1091× |
| md-grid/large | Complete call | 0.983× | 0.978× | +0.6% (-1.5% to +1.6%) | 0.9804× |
| md-grid/large | Compiled entry | 0.957× | 0.962× | -0.5% (-1.5% to +3.2%) | 0.9656× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 65 → 57 | 8 → 0 | 105,856 → 0 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 65 → 57 | 8 → 0 | 437,248 → 0 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 65 → 57 | 8 → 0 | 1,588,096 → 0 |

## Arithmetic in mixed groups

Each updated lane has one division. A successful check replaces two scalar divisions with a single two-lane division. Counts come from the exact input traversal with both branches checked in each timed worker.

| Case | Scalar divisions | Two-lane divisions |
| --- | ---: | ---: |
| md-grid/small | 230 → 94 | 0 → 68 |
| md-grid/stock | 654 → 262 | 0 → 196 |
| md-grid/large | 1990 → 826 | 0 → 582 |

## Common range transitions

The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.

| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |
| --- | ---: | ---: | ---: |
| md-grid/small | 226 | 19 → 15 | 36,160 → 21,696 |
| md-grid/stock | 819 | 19 → 15 | 131,040 → 78,624 |
| md-grid/large | 3,150 | 19 → 15 | 504,000 → 302,400 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.075× → 1.065× |
| Compiled entry | 1.111× → 1.121× |

Cases below the unrounded upper 95% bound at both boundaries went from 12/30 to 13/30.
