# Coefficient reuse across wider dense product tiles

A packed three-product chain has a private row-major right producer. The two trials widen its ordered dot tiles under the existing checked loan and shape admission. The largest tile in each trial holds sixteen SIMD accumulators. The two-row trial shares each left coefficient across up to sixteen columns. The four-row trial shares it across up to eight columns and uses each RHS vector in twice as many rows.

Both trials preserve the original left producer, final consumer, reduction order and buffer layout. The original and decoded edge workers match 600 invocations per candidate, including empty reductions, odd and fringe geometry, signed zero, distinct NaNs and bounded allocation refusals. Only 3mm changes among the nine checked programs.

| Reached middle-product work per call | Selected | Two rows | Four rows |
| --- | ---: | ---: | ---: |
| Reduction-body instructions | 23,448 | 15,336 | 15,432 |
| Reduction steps reached | 840 | 432 | 360 |
| Left coefficient loads | 2,832 | 864 | 1,296 |
| Right vector loads | 1,320 | 2,376 | 1,320 |
| Ordered vector products | 4,752 | 4,752 | 4,752 |
| Vector frame transfers in reduction loops | 0 | 0 | 0 |

The wider four-row tile restores the original right-vector traffic and still executes fewer reduction-body instructions. Each production ratio uses a fresh strict C control. Each result pools two 24-block confirmations.

| Trial | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Two rows × 16 columns | Complete call | 1.053× | 1.205× | -12.60% | -18.26% to +0.93% |
| Two rows × 16 columns | Compiled entry | 1.251× | 1.607× | -22.14% | -26.10% to -16.96% |
| Four rows × 8 columns | Complete call | 1.058× | 1.189× | -10.97% | -19.65% to +1.00% |
| Four rows × 8 columns | Compiled entry | 1.276× | 2.725× | -53.16% | -55.36% to -51.65% |

## Executable and cache preparation controls

The compiler's existing arithmetic and each candidate arithmetic were also linked at the same function address with byte-identical surrounding text. These are diagnostic comparisons. The production results above govern selection.

| Trial | Boundary | Selected body / C | Trial body / C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Two rows × 16 columns | Complete call | 1.281× | 1.138× | +12.55% | -2.42% to +27.46% |
| Two rows × 16 columns | Compiled entry | 1.359× | 1.734× | -21.62% | -27.49% to -14.71% |
| Four rows × 8 columns | Complete call | 0.964× | 1.213× | -20.59% | -25.21% to -11.31% |
| Four rows × 8 columns | Compiled entry | 2.296× | 2.690× | -14.66% | -33.06% to +0.00% |

Moving the selected arithmetic unchanged into the four-row executable's layout moved entry from 1.190× to 2.296× C (-48.16%, 95% interval -56.20% to -31.83%). The arithmetic bytes match. The surrounding executable and the arithmetic address change together in that diagnostic, so the individual contributions remain open.

The cache control switches the 32 MiB sweep on and off before the normal compiled-entry timer inside the same linked worker. The three workers share the same arithmetic address and identical executable text outside the replaced arithmetic range. All 144 calls returned the same checked data. Ratios in this table use the selected diagnostic worker as the denominator.

| Trial | With sweep / selected | Speedup | Without sweep / selected | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Two rows × 16 columns | 1.342× | -25.49% | 1.324× | -24.49% |
| Four rows × 8 columns | 1.862× | -46.30% | 2.061× | -51.47% |

Both entry losses persist without the sweep in the controlled layout. Separate warm profiles bind the exact numerical bytes from all three Objects and locate the product loops at two sampling periods. Those samples measure where execution was observed. The origin of the larger linked-layout effect remains unresolved.

The selected compiler retains its current packed chain. Holdout observations did not enter either experiment.
