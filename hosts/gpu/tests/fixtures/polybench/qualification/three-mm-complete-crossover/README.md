# 3mm complete-call crossover

The official 3mm result was **1.401× → 2.198× C, −36.24%** (95% interval −44.33% to −5.09%). Reusing the two original executable paths produced much smaller changes in three independent batches, with both positive and negative signs. The published performance table retains its original measurement.

The previous and current Mech workers have identical SHA-256 digests, identical command arguments after the executable name, and distinct file identities. All 72 archived and 864 new observations validate all 352 cells on both the warm and measured calls. The official block orders gave each Mech label eight first, eight second and eight third positions. The newer path nevertheless recorded at least twice its block’s C time in 15/24 processes, compared with 8/24 for the older path. The newer path was slower than its paired older path in 17/24 blocks.

The diagnostic ran three independent 24-block batches. Each block contained the original two paths, the reversed-label comparison and a duplicate comparison on each single path. The order of the four conditions and the position of each actor within its triple were balanced prospectively. The first forward batch reused the exact original 3mm actor order. Each triple included the same strict complete-call C actor.

| Batch | A / B path | A / C | B / C | A/B speedup | Paired 95% interval |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | Old / new | 2.312× | 2.193× | +5.43% | -5.10% to +52.93% |
| 1 | New / old | 1.506× | 1.722× | -12.58% | -33.52% to +56.74% |
| 1 | Old / old | 1.792× | 1.461× | +22.68% | -8.41% to +66.71% |
| 1 | New / new | 2.124× | 2.119× | +0.26% | -32.93% to +43.02% |
| 2 | Old / new | 1.591× | 1.613× | -1.38% | -26.77% to +60.07% |
| 2 | New / old | 1.574× | 2.029× | -22.41% | -40.41% to +42.40% |
| 2 | Old / old | 2.318× | 1.843× | +25.76% | -26.19% to +83.52% |
| 2 | New / new | 1.579× | 1.916× | -17.60% | -32.48% to +41.59% |
| 3 | Old / new | 1.492× | 1.337× | +11.59% | -33.24% to +47.21% |
| 3 | New / old | 1.964× | 2.331× | -15.73% | -28.79% to +36.32% |
| 3 | Old / old | 2.213× | 1.598× | +38.48% | -17.76% to +84.48% |
| 3 | New / new | 1.571× | 1.537× | +2.21% | -35.21% to +50.02% |

## Path and order effects

These estimates divide each Mech observation by its own block’s C measurement, then compare the two median ratios. Resampling keeps all four conditions together within each block and respects the original epochs and independent batches.

| Comparison | Estimated ratio | Relative difference | 95% interval |
| --- | ---: | ---: | ---: |
| Older path / newer path, using both label assignments | 1.076× | +7.62% | -15.74% to +28.71% |
| A / B label, using both same-path controls | 1.169× | +16.92% | -6.53% to +38.94% |
| First / second Mech process in each same-path triple | 1.087× | +8.69% | -11.10% to +32.67% |

All three intervals include parity. The forward comparison even changed direction between batches. Running the older path against itself gave apparent label effects from +22.68% to +38.48%, each with a wide interval. The evidence supports a variable one-call measurement. It does not identify a specific hardware cause. Compilation changes did not alter the 3mm worker.

The child processes used the same working directory, filtered environment, command arguments and timer boundaries throughout. The host record contains the environment fingerprint, working directory and executable identities. The earlier official run did not archive its environment values or CPU placement, so those historical states cannot be compared. Calls in this diagnostic were exclusively 3mm, whereas the published schedule interleaved all 15 optimization cases.

Run `python3 verify.py` for offline verification of worker identity, archived and fresh stdout, original and new ratios, and bootstrap intervals. Source files, predeclared schedules and inputs to the statistical reductions are included. `crossover.py` records timings only with an explicit run and matching plan fingerprint.
