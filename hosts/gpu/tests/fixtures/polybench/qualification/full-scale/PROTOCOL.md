# Full-size public evaluation

Freeze the code of PR #1001 at `d0c20f72e79212a74fe60eca3baed7c38b971f12`.
Evaluate all 30 programs at each of MEDIUM, LARGE and EXTRALARGE using the public
release compact CLI, the pinned PolyBench/C 4.2.1-beta sources and the same
strict Clang F64 flags as the prior qualification. No program or compiler tuning.
Rebuild the earlier eight sampled cases. Keep their historical observations separate.

Use the original entry and complete-call timer bodies with one warm-up, the
reference cache walk and full live-out verification outside the timers.
The untimed C adapter streams binary F64 results and exports initializer values
as round-trippable text for the public app. Retain at most one input set on disk
at a time. Check both C complete-call results, output shape and every Mech cell.
Require finite values and absolute error at most the greater of 1e-9 and 1e-10
times the larger absolute value. Reuse a verification receipt only for exactly
matching input, C result and Mech result SHA-256 hashes. Reject output drift.
Preflight all MINI inputs and C outputs against the archived corpus and both
Mech calls against C. Exercise the verifier with incorrect, truncated and NaN data.

Each dataset has one campaign with 24 matched blocks, two observations per actor
per boundary per block. Seed 687311 shuffles programs, lanes and first actor.
Reverse the actor order in the other half of each block. For coverage, collect
the first half of block 1 for all three sizes before completing each size in turn.
This first half visits smaller live-outs first with randomized ties. These are
provisional point estimates, included in the final sample, never independent
experiments. Report no confidence claims until the full schedule is complete.
Keep every failure. A launch exceeding 900 seconds is censored and cannot win.
Skip further repetitions of a failed lane, still attempting the other lane.
Store interrupted attempts and continue from the first unfinished pair.

Use the ratio of medians, equal-weight geometric means, the prior 5,000 matched
block bootstrap draws and simultaneous log-ratio bands across both boundaries
within each dataset. A confirmed win requires an unrounded 95% upper limit below
one. Report coverage and any censored comparisons alongside the estimates.
