# Reuse standalone matrix storage for selected rows

A closed affine map can use a row or column mask when every changed path shares one axis equality and the complement is the same cell of one input. The compiler retains predicates inside the selected span. It checks and computes that span in private scratch, then publishes its cells back into an admitted last-use backing. Bounded heaps enter the original whole-map adapter and preserve allocation-denial origins.

ADI removes 1,440 payload requests across its forward and backward sweep maps. Requested payload bytes fall from 5,062,400 B to 454,400 B. The peak payload counter drops from 19,360 B to 16,160 B. The entry code grows from 69,260 B to 93,040 B, and the entry stack grows from 9,040 B to 15,424 B. The emitted entry also contains the original bounded-heap adapter.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| ADI, focused | Complete call | 11.021× | 3.782× | +191.42% |
| ADI, integration | Complete call | 11.167× | 3.861× | +189.24% |
| Optimization geometric mean | Complete call | 2.400× | 2.224× | +7.93% |
| ADI, focused | Compiled entry | 11.380× | 3.850× | +195.55% |
| ADI, integration | Compiled entry | 11.219× | 3.921× | +186.10% |
| Optimization geometric mean | Compiled entry | 2.409× | 2.236× | +7.72% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 3/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

ADI is the sole changed Object and improves on both clocks in both campaigns. SYRK measures 1.043× C and 1.039× C on complete calls with identical Objects.

All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler’s output bits. ADI also passes the checks for altered domains, aliased views, signed zeros, NaNs, cancellation and bounded allocation behavior. Each timed stage uses 24 balanced observations per program per arm.
