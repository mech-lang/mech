# Ordered product producer panels

The selected compiler is ed1ecdd3753fd6b74968c495da437ddc13a4f92c. These trials preserve the original 2mm inputs, arithmetic order, storage admission, and result interface. The compiler forwards each completed dot to the ordered consumer. The four-column panel reuses two left coefficients across four ordered dots and handles a two-column remainder.

Each variant passed 804 source and decoded edge invocations with matching result bits and refusal statuses. The checks cover empty and odd geometry, cancellation, distinct quiet and signaling NaNs, signed zero, bounded storage, and allocation denial. Only 2mm Objects and workers changed among nine focused programs.

| Reached work per 2mm call | Selected | Previous two-column panel | Four-column panel | Adjacent-column sums | Shorter live ranges |
| --- | ---: | ---: | ---: | ---: | ---: |
| Numerical loads | 8,472 | 6,672 | 5,264 | 5,264 | 5,264 |
| Combined coefficient loads and broadcasts | 6,624 | 3,168 | 1,760 | 1,760 | 1,760 |
| Separate broadcasts | 2 | 2 | 2 | 290 | 336 |
| Data vector stores | 336 | 192 | 192 | 192 | 192 |
| Floating vector multiplies | 6,960 | 6,960 | 6,960 | 6,960 | 6,960 |
| Ordered vector adds | 6,816 | 6,816 | 6,816 | 6,816 | 6,816 |
| SIMD interleaves | 0 | 336 | 336 | 0 | 0 |
| Repeated vector frame loads | 0 | 336 | 416 | 544 | 368 |
| Repeated vector frame stores | 0 | 0 | 96 | 96 | 32 |
| Arithmetic body bytes | 1,956 | 3,432 | 6,136 | 6,124 | 6,096 |
| Arithmetic frame bytes | 8,256 | 224 | 288 | 288 | 272 |

The wider panel removes 1,408 coefficient loads per call relative to the previous two-column panel. It spills three consumer sums across blocks. Adjacent-column sums remove 336 interleaves. The resulting body still spills two sums and its scalar scale vector. Placing scalar epilogue vectors at use and retiring each weight before the next load cuts repeated frame loads from 544 to 368 and repeated frame stores from 96 to 32. One output-sum spill and the zero-seed loads remain.

## Ordinary linked workers

Each row pools two independent 24-block confirmations with fresh matched strict C measurements.

| Trial | Boundary | Selected Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| [Four-column producer panel](four-column-panel/confirmation/README.md) | Complete call | 1.407× | 1.833× | -23.26% | -28.71% to -11.23% |
| [Four-column producer panel](four-column-panel/confirmation/README.md) | Compiled entry | 1.741× | 2.123× | -18.01% | -21.95% to -14.15% |
| [Adjacent-column sums](adjacent-column-sums/confirmation/README.md) | Complete call | 1.351× | 1.218× | +10.92% | +2.45% to +17.27% |
| [Adjacent-column sums](adjacent-column-sums/confirmation/README.md) | Compiled entry | 1.663× | 2.006× | -17.10% | -21.91% to -13.90% |
| [Shorter SIMD live ranges](shortened-simd-lifetimes/confirmation/README.md) | Complete call | 1.365× | 1.406× | -2.90% | -13.90% to +6.66% |
| [Shorter SIMD live ranges](shortened-simd-lifetimes/confirmation/README.md) | Compiled entry | 1.543× | 1.741× | -11.37% | -17.80% to +1.70% |

## Executable placement controls

The first control substitutes the selected and adjacent-column arithmetic at the same starting address in one linked wrapper layout. The remaining executable text matches. A separate same-worker comparison measures timing variation.

| Boundary | Selected body / C | Adjacent-column body / C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.361× | 1.205× | +12.93% | +4.43% to +20.49% |
| Compiled entry | 2.274× | 1.923× | +18.27% | +9.21% to +29.70% |

The second control puts two exact copies of the adjacent-column body on the same 16 KiB page at offsets 1,024 and 8,192. The two linked workers differ in just the branch instruction that selects the copy. The output checks passed for both linked workers.

| Boundary | Later copy / C | Earlier copy / C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.640× | 1.147× | +42.94% | +34.55% to +47.10% |
| Compiled entry | 1.667× | 2.073× | -19.60% | -31.61% to -11.52% |

The earlier address changes complete-call and compiled-entry results in opposite directions. Adding an unused copy also changes both observations at the ordinary address. Page containment alone cannot explain the placement sensitivity.

The adjacent-column schedule has a confirmed complete-call gain and a compiled-entry regression in the ordinary workers. Reducing spills did not recover production entry performance. The selected compiler stays in use. The holdout results remain those of the last selected suite.
