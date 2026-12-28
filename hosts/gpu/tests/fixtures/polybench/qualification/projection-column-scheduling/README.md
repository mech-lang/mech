# Four-column scheduling for private ordered projections

Both changes were tested on the unchanged Gram–Schmidt optimization program. Each used the accepted private-bank compiler as the matched control. Both source forms produced the same 2,100 live-out words.

| Candidate | Boundary | Previous Mech/C | New Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Four columns, fully unrolled | Complete call | 3.012× | 3.268× | −7.84% | −12.93% to +5.93% |
| Four columns, fully unrolled | Compiled entry | 2.394× | 2.666× | −10.22% | −14.54% to −6.00% |
| Four columns, four-row chunks | Complete call | 2.951× | 2.970× | −0.61% | −3.57% to +6.65% |
| Four columns, four-row chunks | Compiled entry | 2.361× | 2.620× | −9.89% | −13.64% to −3.73% |

The fully unrolled variant moves 210 paired tiles to 98 four-column tiles and 14 paired remainders, with 15 scalar tails in both cases. The reached vector stack reloads in the paired and four-column bodies increase from 2,940 to 4,998. The frame increases from 2,816 B to 3,184 B.

The blocked revision removes vector stack reloads from both four-row bodies. It reloads the same normalized factors in the dot and the residual traversal, for 3,920 scalar factor loads in the full tiles. The two row-group backedges execute 490 times each. The residual backedge accounts for 403 of 4,177 and 238 of 2,294 phase samples in the two diagnostic profiles. These samples locate the loop. They do not isolate a per-instruction cycle cost. The frame is 2,832 B.

The accepted two-column compiler remains in use. Both experiments used optimization measurements only. The [latest complete and holdout results](../complete-and-inner-private-bank-map-placement/README.md) remain the published milestone.

[Unrolled comparison](component-projection-four-column-unrolled/README.md) · [Blocked comparison](component-projection-bounded-rows/README.md)
