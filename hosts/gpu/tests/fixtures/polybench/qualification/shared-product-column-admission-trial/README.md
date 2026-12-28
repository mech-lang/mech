# Admit borrowed columns using the matrix geometry

The compact compiler checks the shared matrix once. The existing nonempty, representable matrix span bounds either column length. Each borrowed factor and bias then proves its exact rows, single column, initialized capacity, owner, pointer and full span without a checked rows-by-columns multiplication. A reused descriptor must still match every consumer's shape. Any refusal follows the ordinary continuation.

The original and decoded Objects passed 2,296 dynamic invocations with matching output bits, allocation receipts and source errors. The edge cases cover aliased and owned inputs, disallowed geometry, signed zero, nonfinite inputs, bounded storage and denial. The five-program scope check changed only bicg, mvt in either form.

| Program | Reached dimension multiplications before allocation | Reached high-word overflow multiplications | Reached compares |
| --- | ---: | ---: | ---: |
| MVT | 5 → 1 | 5 → 1 | 52 → 20 |
| BICG | 3 → 1 | 3 → 1 | 30 → 14 |

Selected comparator source `71df3d455b47bda6b256db827bc36a98bd0677aa`. Both confirmations include fresh strict C timings.

| Program | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.263× | 1.178× | +7.18% | +1.37% to +14.76% |
| MVT | Compiled entry | 1.017× | 0.983× | +3.49% | -7.40% to +11.12% |
| BICG | Complete call | 0.607× | 0.699× | -13.07% | -21.07% to -6.21% |
| BICG | Compiled entry | 0.608× | 0.649× | -6.34% | -13.24% to +2.15% |

The complete-call speedup on the four-column-input source warrants a scoped follow-up. BiCG regressed in the shared version, so this two-program trial was not selected.
