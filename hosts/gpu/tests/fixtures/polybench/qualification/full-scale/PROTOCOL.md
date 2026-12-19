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

## Single-pair survey

The evaluation scope changed during the first pass. The [initial plan](https://github.com/mech-lang/mech/blob/315cf3c6ad4d95ab2ce3d85a02076947781f69f6/hosts/gpu/tests/fixtures/polybench/qualification/full-scale/PROTOCOL.md)
specified a coverage pass followed by balanced repetitions. Only the coverage
pass is requested for optimization planning. The original plan remains in the
archive for provenance. Its scope record limits execution to the first pair
at each boundary. No repetition is used to improve a ratio.

Each size receives exactly one Mech and one C launch per program and boundary.
Keep the original ordering with seed 687311, smaller live-outs first within
each size and randomized ties, boundary order and actor order. Keep the same
binary, warm-up, cache walk, timers, validation and raw journal. The transition
interrupted only input export for LARGE Seidel 2D before either timed launch.
All earlier comparisons remain included. The coverage controller verifies that
the jobs exactly match the first 180 pairs of the original schedule before
it runs. A launch exceeding 900 seconds is censored. Preserve all failures,
attempt the other lane and report the resulting coverage without estimating
an unobserved ratio.

Report single-pair Mech/C ratios and equal-weight geometric means by size
and boundary. Counts below 1× describe these observations. They carry no
confidence claim. Repeated measurements belong in a later qualification.
