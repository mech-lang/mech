# Reusing the compact workspace-mode read

Local experiment `d8bfe5e2f0` compared with `40630f7eed` against strict Clang 23.1.4 C on Apple M3.

Selection retains the pushed packed-bias compiler. The 95% intervals over all four audited layouts give marginal losses on stock complete calls and at both large boundaries. The small results are inconclusive.

| Backprop size | Boundary | Fresh Mech/C | Speedup | All four placements |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.014× → 1.006× | +0.9% (-1.3% to +1.3%) | +0.1% (-0.7% to +1.0%) |
| small | Compiled entry | 0.993× → 1.007× | -1.4% (-2.2% to +1.4%) | -0.1% (-0.7% to +0.7%) |
| stock | Complete call | 0.977× → 0.980× | -0.3% (-0.6% to 0.0%) | -0.4% (-0.6% to -0.1%) |
| stock | Compiled entry | 0.977× → 0.978× | -0.1% (-0.4% to +0.1%) | -0.1% (-0.3% to +0.3%) |
| large | Complete call | 0.977× → 0.981× | -0.4% (-0.8% to -0.2%) | -0.2% (-0.4% to -0.1%) |
| large | Compiled entry | 0.976× → 0.981× | -0.5% (-0.6% to -0.1%) | -0.3% (-0.4% to -0.1%) |

The generated body replaces 16 workspace-mode queries per example with a shared entry read. The small, stock, and large totals are 861 → 206, 3,423 → 816, and 6,846 → 1,631. Five queries per example remain in other code. The entry shrinks from 67,376 to 66,896 bytes and its frame grows from 4,304 to 4,320 bytes.

Both column leaves and the 23 words in the hottest ordered update loop match exactly. Matching the loop's absolute address confirms the stock complete-call loss. Its large estimates are inconclusive at that single layout. Both fixed entry offsets and the primary layout contribute along with that check.

The accepted workspace-mode helper accounts for 0.064% to 0.207% of warm compiled-entry samples. The candidate root attracts slightly more samples in five of the six size/period pairs. Root stack traffic moves in both directions. The profiles leave the individual cause of the small net losses unresolved.

All 631 focused tests, 432 denied-allocation comparisons, and the 30 original and decoded C qualifications passed. The audit retains 2,880 primary, 576 fixed entry, and 288 hot-loop-matched triplets. The holdout stayed frozen throughout.
