# Admit borrowed columns using the matrix geometry

The compact compiler checks the shared matrix once. The existing nonempty, representable matrix span bounds either column length. Each borrowed factor and bias then proves its exact rows, single column, initialized capacity, owner, pointer and full span without a checked rows-by-columns multiplication. The compiler selects this route for two factor columns and two bias columns with distinct descriptors. Any refusal follows the ordinary continuation.

The original and decoded Objects passed 2,296 dynamic invocations with matching output bits, allocation receipts and source errors. The edge cases cover aliased and owned inputs, disallowed geometry, signed zero, nonfinite inputs, bounded storage and denial. The five-program scope check changed only mvt in either form.

| Program | Reached dimension multiplications before allocation | Reached high-word overflow multiplications | Reached compares |
| --- | ---: | ---: | ---: |
| MVT | 5 → 1 | 5 → 1 | 52 → 20 |
| BICG | 3 → 3 | 3 → 3 | 30 → 30 |

Selected comparator source `71df3d455b47bda6b256db827bc36a98bd0677aa`. Both confirmations include fresh strict C timings.

| Program | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.249× | 1.142× | +9.43% | -0.20% to +17.30% |
| MVT | Compiled entry | 0.916× | 0.905× | +1.12% | -5.52% to +10.37% |

The MVT Objects, complete-call workers and entry workers are byte-identical between the original and scoped trials. Four independent confirmations of the same A, B and strict C executables give the following results. BiCG's original and decoded Objects and workers match the selected baseline.

| MVT boundary | Previous Mech/C | Selected Mech/C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.256× | 1.160× | +8.30% | +2.59% to +13.68% |
| Compiled entry | 0.965× | 0.943× | +2.30% | -4.06% to +8.26% |

Select the confirmed MVT complete-call gain. The compiled-entry effect remains inconclusive. The renamed swapped-result program exercises the same admission proof. BiCG and the other 28 programs retain their original Objects and timing workers.

[Original two-program trial](../shared-product-column-admission-trial/README.md)
