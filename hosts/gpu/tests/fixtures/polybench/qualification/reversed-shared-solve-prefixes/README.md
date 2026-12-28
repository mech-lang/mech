# Share ordered prefixes across consecutive triangular solves

The compact compiler proves that the current row and the following row consume the same solved vector prefix. The two dots share those loads and retain each row's ordered multiplication and addition. The second row adds its dependency on the first new solution after the shared prefix. The existing state constructor advances from the second row on success.

Entry checks cover fixed current spans, a separately retained right-hand side and disjoint backing. Both results must pass before either store. A failed pair returns to the original checked fold at its first row. The ordinary path covers lone rows, shorter extents and failed checks. The source-work build retains its established per-site observations.

On the recorded 40-row Trisolv input, the reached schedule groups rows 2 through 39 into 19 pairs. Reads of previously solved cells in the dots fall from 780 to 400, while the same 780 ordered products and 40 solutions remain. The generated phase grows from 648 B to 1,212 B and its frame from 112 B to 160 B. Both builds make one 320-byte payload request.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Trisolv, focused | Complete call | 0.809× | 0.762× | +6.26% |
| Trisolv, integration | Complete call | 0.810× | 0.757× | +7.03% |
| Trisolv, confirmation | Complete call | 0.827× | 0.747× | +10.76% |
| Optimization geometric mean | Complete call | 1.738× | 1.743× | -0.31% |
| Trisolv, focused | Compiled entry | 1.396× | 1.094× | +27.60% |
| Trisolv, integration | Compiled entry | 1.285× | 1.225× | +4.96% |
| Trisolv, confirmation | Compiled entry | 1.215× | 0.982× | +23.65% |
| Optimization geometric mean | Compiled entry | 1.787× | 1.779× | +0.44% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 5/15 | 4/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Trisolv improves in all three fresh comparisons. Both focused compiled-entry intervals exclude zero. Its 0.982× confirmation is a separate measurement from the 1.225× full-suite entry, which determines the score above. The full-set intervals include zero. Trisolv is the sole changed Object.

All 30 original and decoded compacts qualify against strict C and reproduce the preceding compiler's output bits. Extra linked checks cover both pair positions failing after earlier pairs, nonfinite values and signed zeros, aliasing, empty and short solves, odd tails, out-of-range and overflowing limits, and bounded allocation. Each timed stage uses 24 balanced observations per program per arm.
