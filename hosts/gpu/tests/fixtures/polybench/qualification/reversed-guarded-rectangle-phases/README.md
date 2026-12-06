# Stage rectangular maps with checked result geometry

A complete tagged phase can use the exact declared result extents for its private banks. For a runtime range with a fixed starting value, the compiler derives the required ending value from that extent and the selected range convention. The emitted map checks the reached ending values before using the private layout. The surrounding phase discards its unpublished banks and replays the original checked source on a miss. Bounded heaps keep the source allocation sequence.

Jacobi 2D now carries both matrices through the full recurrence. Each half-step writes a private bank, and the phase publishes the final result once. The recorded input makes two payload requests in place of forty. Requested payload bytes fall from 288,000 to 14,400. The original and decoded outputs remain bitwise identical to the preceding compiler.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 2D, focused | Complete call | 5.373× | 4.525× | +18.74% |
| Jacobi 2D, focused | Compiled entry | 5.110× | 4.388× | +16.45% |
| Jacobi 2D, integration | Complete call | 5.315× | 4.557× | +16.64% |
| Jacobi 2D, integration | Compiled entry | 5.161× | 4.347× | +18.73% |
| Optimization geometric mean | Complete call | 3.341× | 3.332× | +0.29% |
| Optimization geometric mean | Compiled entry | 3.439× | 3.406× | +0.96% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 2/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Both whole-set intervals overlap zero. Jacobi 2D is the only changed Object and improves in both matched runs. The parity holdout has no new timing samples.

All thirty original and decoded programs pass the strict C output checks and match the preceding compiler bit for bit. The selected map was also checked at shorter and oversized bounds, zero and odd trip counts, malformed input geometry, aliases, nonfinite data and bounded allocation denial. The receipts compare exact output bits, status, source origin, input immutability and bounded storage behavior. Each timing stage uses 24 balanced observations per program per arm.
