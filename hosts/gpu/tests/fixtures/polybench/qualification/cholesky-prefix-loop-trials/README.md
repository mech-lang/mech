# Cholesky ordered prefix trials

Each schedule keeps the existing private result storage and source-ordered arithmetic. Original and decoded workers agreed with the preceding compiler on square and rectangular data, signed zero, exceptional results and bounded allocation behavior.

| Trial | Executed work | Complete call / C | 95% speedup interval | Compiled entry / C | 95% speedup interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Split loop body | 1,224 fewer instructions in the reached prefix bodies | 0.988× → 0.983× (+0.53%) | -3.78% to +3.36% | 0.864× → 0.882× (-1.98%) | -6.57% to +1.25% |
| Contiguous unrolled body | 1,794 fewer instructions in prefix bodies and the final tail test | 0.967× → 0.955× (+1.31%) | -1.95% to +3.35% | 0.882× → 0.882× (+0.01%) | -2.07% to +2.66% |
| One invariant row limit | 250 fewer conditional compares in the private phase | 0.961× → 0.954× (+0.67%) | -3.64% to +3.37% | 0.882× → 0.868× (+1.65%) | -2.20% to +7.80% |

The second schedule includes two additional independent confirmations with identical actors. Its main backedge executes 408 times compared with 978 originally, and its final condition executes 162 times. Both unrolled schedules execute the same 978 ordered term pairs and reach the same 4,890 vector loads.

The row-limit proof computes the admissible end of an already checked row once. A tall rectangular case exercised the separate column constraint, and the fixed square case carries the row bound directly.

All pooled intervals for speedup cross zero. The published compiler keeps its existing Cholesky schedule.

Run `python3 verify.py` to reproduce the statistics and check the worker fingerprints, archived outputs, and observed calls.
