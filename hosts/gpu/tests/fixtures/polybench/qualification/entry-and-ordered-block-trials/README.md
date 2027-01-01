# Complete-call and compiled-entry follow-up experiments

Both recorded timing comparisons used fresh optimization-only Mech A, Mech B and strict C triples. All existing complete and compiled-entry contracts apply. The published coefficient placement compiler remains selected.

| Experiment | Program | Complete call / C | Compiled entry / C |
|---|---|---:|---:|
| Fresh result publication | gemm | 0.830× → 0.890× | 0.995× → 0.970× |
| Fresh result publication | atax | 0.885× → 0.920× | 1.181× → 1.129× |
| Invariant capture span | durbin | 1.195× → 1.201× | 1.256× → 1.232× |

The fresh-result route removes four allocator-result reads and the reference-count read while retaining the first reference store. Its GEMM complete-call loss was confirmed. The ATAX effects and prepared-entry effects were inconclusive. The Durbin phase checks the immutable capture once and still checks the original prefix 39 times. Its measured effect was inconclusive. The original and decoded exceptional-value and bounded-resource witnesses matched the selected compiler.

Both 3mm four-term variants preserved 9,280 reached packed products. They replaced 1,160 one-term body executions with 280 four-term blocks and 40 tails, and both executed 560 new vector stack accesses. They failed the hot-loop spill prerequisite and were left untimed. 2mm and Doitgen had identical Objects and linked workers in both original and decoded forms.

The [comparison archive](verified-component-runs.tar.gz) contains four independently verified component sets with exact workers, observations and per-process outputs. The [execution archive](checked-execution.tar.gz) contains the reached-work traces, proof receipts and exact experimental patches. No holdout timings were taken for these trials.
