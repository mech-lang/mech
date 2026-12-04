# Check the positive column norm once before normalization

This trial proves that a normalization divisor is the square root of the finite ordered sum of squares over the same unmodified column. It checks the divisor is positive before dividing. A cell with magnitude at least one contributes at least one to the sum, and so has a norm at least one. Smaller finite cells cannot overflow when divided by the square root of even the smallest positive F64. The actual divisions preserve their order and signed-zero behavior. A zero norm and any failed prior check resume the existing source continuation.

The reached phase replaces 300 paired comparisons and 600 vector mask operations with 30 positive-norm comparisons. It performs the same ordered arithmetic, uses the same 720-byte frame, and shrinks from 4,864 to 4,732 bytes. A renamed seven-row variant uses the proof. An adjusted divisor retains all per-pair checks. Exact edge outputs, statuses, origins and storage counters matched in both source forms, including a minimum positive square, large finite squares, underflow, exceptional replay and allocation denial.

The fresh point estimates are close at both boundaries and both intervals include zero. The previous projection-validation compiler remains selected. Only Gram–Schmidt's Objects and workers differed. No holdout was timed for this trial.

Selected compiler source commit `a8bf123d0b5b48f6abc9ff7ee5018be57d334a36`. The pooled comparison uses two independent 24-block confirmations with fresh strict C measurements. Targeted edge invocations compared original and decoded forms on full and partial traversals, changed geometry, exceptional terms, signed zero, bounded storage and allocation denial. The scope audit qualified all 30 original and decoded programs per arm. Component timing covered changed optimization actors.

| Candidate | Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval | Candidate/C 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Check a proved column norm once | Gram–Schmidt | Complete call | 1.280× | 1.298× | -1.41% | -5.05% to +3.27% | 1.250× to 1.343× |
| Check a proved column norm once | Gram–Schmidt | Compiled entry | 1.193× | 1.184× | +0.77% | -5.28% to +5.24% | 1.152× to 1.235× |

Run `python3 verify.py` to check the preserved artifacts and recompute the intervals.
