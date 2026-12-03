# Left-looking dependencies for column pairs

Each destination column depends only on its earlier normalized columns. The left-looking model applies those pivots in increasing order with the original per-dot row order and rounded updates. Within a pair, the left column is normalized before correcting the right one. The active prefix governs which columns get normalized and which R entries are overwritten. Trailing columns still receive every earlier active pivot.

The scalar dependency model matched 1,111 finite cases bit for bit over eight geometries and all their legal pivot cutoffs. Nine exceptional cases declined from both modeled schedules. Initial R and Q used signed zeros and NaN sentinels in positions the computation can leave untouched. The evidence concerns the recurrence only. Native ownership, bounds, register allocation and source replay still require compiler qualification.
