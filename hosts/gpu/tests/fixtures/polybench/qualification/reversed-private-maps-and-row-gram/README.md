# Alternating private maps and same-source products

The [switched optimization set](../../optimization-protocol-reversed.json) selected this build. Each comparison remeasures the preceding compiler and strict C. FDTD 2D, Floyd–Warshall and SYRK are the only changed optimization Objects.

- FDTD 2D writes a second stencil directly into its unpublished bank when its reads of that bank are proved same-cell. The input and alternate checked paths retain the original numerical order.
- Floyd–Warshall alternates two private banks across the recurrence. The recorded case makes one 28,800-byte payload request in place of sixty. The even trip count leaves the result in its owned bank, so no per-pivot scratch copies or terminal copy execute. An odd trip count copies the completed result once.
- SYRK borrows the right transpose of a same-source product and evaluates one ordered dot for each pair of symmetric cells. The speculative product stays private until complete. A NaN replays the full source-ordered product so reflected cells retain their own NaN payloads. Bounded heaps retain source allocation order.

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| floyd-warshall | Complete call | 8.798× | 7.367× | +19.42% |
| fdtd-2d | Complete call | 7.158× | 6.615× | +8.21% |
| syrk | Complete call | 1.571× | 1.230× | +27.64% |
| Optimization geometric mean | Complete call | 5.069× | 4.864× | +4.22% |
| floyd-warshall | Compiled entry | 7.621× | 7.219× | +5.57% |
| fdtd-2d | Compiled entry | 7.123× | 6.620× | +7.60% |
| syrk | Compiled entry | 1.568× | 1.147× | +36.70% |
| Optimization geometric mean | Compiled entry | 4.967× | 4.823× | +2.98% |

The full comparison had **2/15 complete-call wins** and **1/15 compiled-entry wins**. GESUMMV won on both clocks. Trisolv reached 0.985× on its unchanged complete-call Object in this run.

The broad right-transpose experiment improved SYRK entry in both focused runs and slowed Gemver’s entry. Gemver already borrowed the vector transpose, so the broad path added dispatch while leaving the allocation count unchanged. The selected rule uses the symmetric same-source proof. The first private Floyd–Warshall implementation regressed entry with a per-pivot copy. Alternating the banks removed that copy and improved entry in all three matched comparisons.

Both forms of all thirty programs matched the previous compiler’s output bits. The focused edge checks covered zero and odd trip counts, aliasing, special F64 values, and source failures under bounded storage. All timed observations use the switched optimization set. Each stage has 24 balanced triples per program. Decompress observations alongside the recorded statistics to recompute the ratios with `rows` from `scripts/report-polybench-boundaries.py`.
