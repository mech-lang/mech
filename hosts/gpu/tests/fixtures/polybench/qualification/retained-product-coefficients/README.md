# Retain dense product coefficients across column tiles

The experiment targets the middle product in the packed 3mm chain. Each complete four-row band keeps the first eight coefficients of each row across its four-column output tiles. A vector holds two consecutive terms. The shared dot emitter carries every sum through the original suffix in order. The left producer and final consumer retain the selected schedule.

The original and decoded workers each agree with the selected compiler. Each variant passes 696 edge invocations with matching results and refusal statuses across both forms and heap configurations. The checks cover exact-prefix and prefix-plus-tail depths, signed zero, distinct quiet and signaling NaNs, empty and odd geometry, and denied allocations. Only 3mm changes among the six focused programs.

| Reached work per 3mm call | Selected | Extracted lanes | Packed lane duplication |
| --- | ---: | ---: | ---: |
| Numerical loads | 7,184 | 6,608 | 6,608 |
| Scalar operand loads or replicate loads | 2,832 | 2,192 | 2,192 |
| Paired loads | 4,352 | 4,416 | 4,416 |
| Separate vector broadcasts | 1,920 | 2,304 | 2,304 |
| Integer multiplications | 1,696 | 549 | 549 |
| Integer comparisons | 1,043 | 411 | 411 |
| Repeated floating-point frame loads | 0 | 420 | 0 |
| Repeated floating-point frame stores | 0 | 164 | 0 |
| Ordered vector products and additions each | 10,800 | 10,800 | 10,800 |
| Arithmetic code bytes | 2,636 | 4,820 | 4,540 |
| Arithmetic frame bytes | 8,256 | 8,704 | 8,368 |

The first emitter let Cranelift hoist scalar upper-lane extraction ahead of the column loop. The resulting independent scalar definitions occupied registers alongside the original pairs. The revised emitter uses the existing vector lane-duplication instruction selection. Each packed coefficient remains intact until the reached term selects its lane. This removes 584 repeated stack transfers and preserves the 576-load reduction.

## Ordinary timings

The selected compiler is ed1ecdd3753fd6b74968c495da437ddc13a4f92c. Each comparison pools two independent confirmations with fresh strict C measurements at the same boundary.

| Trial | Boundary | Selected Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| [Extracted lanes](extracted-lanes/confirmation/README.md) | Complete call | 1.115× | 1.022× | +9.15% | -3.62% to +22.03% |
| [Extracted lanes](extracted-lanes/confirmation/README.md) | Compiled entry | 1.242× | 2.691× | -53.86% | -55.82% to -39.55% |
| [Packed lane duplication](packed-lanes/confirmation/README.md) | Complete call | 1.018× | 1.413× | -27.93% | -36.55% to -20.88% |
| [Packed lane duplication](packed-lanes/confirmation/README.md) | Compiled entry | 1.197× | 1.586× | -24.55% | -29.91% to -14.82% |

## Same-address control

Each control uses the ordinary benchmark host and links both arithmetic bodies at the same address with identical surrounding executable text.

| Boundary | Selected body / C | Packed-lane body / C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.986× | 1.300× | -24.12% | -35.99% to -16.56% |
| Compiled entry | 1.614× | 1.607× | +0.45% | -6.61% to +9.35% |

The complete-call regression persists with the shared address. The entry effect is inconclusive at that address. The ordinary repaired worker regresses on both timing boundaries. The selected compiler remains in use and no holdout timings were collected in this study.
