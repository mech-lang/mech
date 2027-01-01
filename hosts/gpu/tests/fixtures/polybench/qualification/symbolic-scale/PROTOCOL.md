# Evaluation freeze

The candidate is `de8fe4993183db6a67620d683c88095cf0a058bc`. The comparator is `aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc`. No changes to numerical lowering, binding, allocation, sources or runtime will be selected on the validation observations. A correctness fix requires recording the failed candidate and a fresh freeze.

## Development and transfer

- Measure all 30 MINI and all 30 SMALL programs with the public CLI and qualification harness. Compile the same sources and cross-check all objects, original/decoded packet layouts, public outputs and invalid dimensions.
- Measure the affected prefix and stencil families at MEDIUM. Include LU, LUDCMP, Heat 3D, FDTD 2D, Jacobi 2D and Jacobi 1D. At LARGE use Jacobi 1D and Durbin as linear-storage checks. The self-contained test worker embeds array literals, output oracles and packet metadata in Rust and C. The larger matrices at LARGE need a streaming driver before a full suite is practical on this host. These samples do not stand in for full-size suites.
- For the new external corpus use published Livermore numerical kernels 1 (hydro), 7 (equation of state), and 12 (first difference) at two distinct vector lengths, 257 and 1024, with reproducible finite synthetic inputs. Preserve operation order. Author translations after this freeze, record original provenance, verify against an independent output calculation and report any eligibility, compilation or numerical failures. This tests unseen workloads with project-authored ports. It cannot establish independent third-party replication.
- Previous interference, routing, filter, partition and geometry examples are development data.

## Measurement

Use the strict C flags, input construction, warm-up and cache preparation from the previous qualification. The public application keeps its ordinary input validation. No extra input reads after the cache walk. Compiled entry times the prepared packet invocation with its allocations. Complete call includes binding, destination and heap setup, numerical execution and reclamation. The new direct-result call includes the destination lifetime. Exclude host text parsing and printing, output verification and the initial creation of source inputs from both languages.

For each cohort take one campaign of 24 matched blocks per program and boundary using seed 687311. Shuffle jobs and actors. Rotate actor order so every actor occupies each position once per block. Check every returned output. Share a launch for an identical executable or the identical worker object and packet under the same host. No sample selection, stopping on a win, retiming to replace a result or comparing absolute times across campaigns. Archive failed preflights and interrupted samples separately. Neither correctness-only checks nor work diagnostics count as formal observations.

The statistic is the ratio of actor medians. Speedup is 100 × (prior ratio / current ratio − 1). Use an equal-weight geometric mean over paired successes and report the coverage. Draw 5,000 matched block bootstrap samples as in `scripts/numeric-transfer/campaign.py`. The same block indices apply to every program and boundary. Use two-sided percentile intervals and the 95th percentile of the maximum absolute standardized log-ratio deviation for joint bands across the revised ratios at both boundaries within each named campaign. Report a win only when the corresponding unrounded upper endpoint is strictly below one. Report zero estimated variation as an unavailable joint interval. No claim combines separately qualified cohorts.
