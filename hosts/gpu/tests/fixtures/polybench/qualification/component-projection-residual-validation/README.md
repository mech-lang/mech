# Reuse ordered column norm validation at projection publication

An ordered finite sum of squares proves every cell in that column is finite. In the private projection schedule, the following updates affect only later columns. The compiler checks that every successful pivot reaches the ordered square reduction before its writer, that the residual has no other writer, and that the first pivot and requested limit cover every column. It then reuses the successful checks at publication. A partial traversal, a bypassed fold, or a missed source proof retains the original terminal scan. A nonfinite value still takes the checked continuation.

The exact reached trace removes 300 paired residual loads, 300 finite comparisons and their loop control in both artifact forms. The counted multiplications, additions and divisions are unchanged. The edge workers match input preservation, results, original error origins, cleanup and storage counters, including allocation denial and retry. A renamed seven-row program selects the same proof. A version that bypasses the first ordered norm keeps the first-write projection and retains its terminal scan.

The four matched confirmations select the compiled-entry gain over compiler `40d26c5ca4c976b3cb1c3bdc0183902736eba104`. The complete-call interval includes zero. Only Gram–Schmidt changed in either artifact form. No holdout was timed for this decision.

Selected compiler source commit `a8bf123d0b5b48f6abc9ff7ee5018be57d334a36`. The pooled comparison uses four independent 24-block confirmations with fresh strict C measurements. Targeted edge invocations compared original and decoded forms on full and partial traversals, changed geometry, exceptional terms, signed zero, bounded storage and allocation denial. The scope audit qualified all 30 original and decoded programs per arm. Component timing covered changed optimization actors.

| Candidate | Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval | Candidate/C 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Validate residual columns within the traversal | Gram–Schmidt | Complete call | 1.311× | 1.283× | +2.23% | -0.53% to +6.02% | 1.242× to 1.308× |
| Validate residual columns within the traversal | Gram–Schmidt | Compiled entry | 1.230× | 1.201× | +2.39% | +0.03% to +4.56% | 1.179× to 1.224× |

Run `python3 verify.py` to check the preserved artifacts and recompute the intervals.
