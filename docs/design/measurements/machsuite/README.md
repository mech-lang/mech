# MachSuite compiler experiments

The active compiler work is in [PR #1020](https://github.com/mech-lang/mech/pull/1020). This branch preserves the experiments behind it. Keep it separate from the compiler stack. Its source tree matches [the last measured compiler](https://github.com/mech-lang/mech/commit/2abe1f96d1d9a9fc01fc5c060e40117dd475b2b8) outside this directory. Archive merges retain the original Git commits for 126 experimental revisions without applying their changes to that tree. Some of those alternatives were rejected or superseded.

## Where to start

- [Compiler index](compiler-history.md) links the 262 measured compiler revisions to their original commits. [Machine-readable metadata](compilers.json) includes driver hashes where recorded. Branch names in this file identify the original local experiments.
- [Primary cases](programs/cases) cover ten kernels at three sizes. Each program and each of the [nine holdouts](programs/heldout-fixtures) has typed inputs and an expected result.
- [Last complete timing report](reports/full-domain-schedule-timings.md) and [confidence intervals](reports/full-domain-schedule-intervals.md) cover all 39 cases at `1525078e2f`. The [selection record](full-domain-schedule-selection.json) describes the decision before the holdout was opened.
- [Run index](runs.json) lists 882 runs including 362 matched comparisons. Each directory in [measurements](measurements) contains a result summary and gzip-compressed JSON Lines observations. The recorded checksums cover the original uncompressed bytes.
- [Earlier studies](initial), [reports](reports), [layout comparisons](layouts) and [experiment sources](replay-work) preserve the development history, including plans, proof data, source patches and diagnostic scripts.

## Last measured change

[Common index admission](common-index-experiment-plan.json) replaced repeated checks for equivalent fixed reads with a single admission check. The [four-layout comparison](layouts/common-index-all-layouts.json) used 192 paired blocks per layout and timing boundary for each affected MD Grid size. The original runs compared Mech with strict Clang 23.1.4 C on Apple M3. A Mech/C ratio below 1 means Mech took less time. Speedup is the previous Mech time divided by the candidate time, minus one.

| MD Grid | Boundary | Mech/C at `1525078e2f` | Mech/C at `2abe1f96d1` | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | 1.659 | 1.705 | −2.70% | −4.62% to −0.61% |
| Small | Compiled entry | 1.587 | 1.593 | −0.39% | −3.29% to +1.58% |
| Stock | Complete call | 1.090 | 1.098 | −0.74% | −1.44% to +0.09% |
| Stock | Compiled entry | 1.057 | 1.044 | +1.21% | +0.52% to +1.98% |
| Large | Complete call | 0.903 | 0.896 | +0.74% | +0.54% to +0.90% |
| Large | Compiled entry | 0.893 | 0.886 | +0.86% | +0.66% to +1.03% |

The small complete call slowed down. The large case improved at both boundaries, and the stock case improved at compiled entry. No final holdout for `2abe1f96d1` was recorded here. Performance after integrating the newer PolyBench compiler remains unmeasured.

## Verify or inspect the archive

Run `python3 verify.py` from this directory to check every observation stream, the corresponding result checksums, the fixtures and the revisions in matched comparisons. With the full Git history available, add `--history` to check that all 262 measured commits are reachable from the archive branch.

Use `git show <commit>` to inspect a trial, or `git worktree add --detach ../trial <commit>` to check it out separately. The archive omits executables, Cargo build output, compiler objects and other local scratch data. Historical scripts are source snapshots. They may edit a checkout or depend on original build directories, tools and artifacts. Machine-specific paths were made relative, patch metadata was stripped of email addresses and links to local files were removed. The original observations are unchanged.
