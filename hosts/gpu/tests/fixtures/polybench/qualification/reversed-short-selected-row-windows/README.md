# Specialize short, runtime-selected rows

An exact row mask fixes one output row from an admitted current selector. The compiler partitions its columns using the source predicates, proves each horizontal read span, and checks the varying row addresses once. The emitted row evaluates its SIMD spans and scalar cells in private storage. The existing checked adapter handles declined rows and preserves source errors.

ADI reaches 1,440 row maps with 18 computed cells and two identity cells per row. Four emitted numerical bodies each contain nine packed stores and two scalar stores. On that path the compiler bypasses the generic map frame and per-pair loop. The entry stack drops from 15,488 B to 14,816 B. [Executed work](executed-work.json) · [Previous ADI profile](previous-profile.json) · [Current ADI profile](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| ADI, focused | Complete call | 2.729× | 1.501× | +81.75% |
| ADI, confirmation | Complete call | 2.831× | 1.557× | +81.85% |
| ADI, integration | Complete call | 2.867× | 1.547× | +85.30% |
| ADI, integration-repeat | Complete call | 2.845× | 1.558× | +82.65% |
| Optimization geometric mean, repeat | Complete call | 1.286× | 1.244× | +3.42% |
| ADI, focused | Compiled entry | 2.795× | 1.500× | +86.31% |
| ADI, confirmation | Compiled entry | 2.882× | 1.569× | +83.67% |
| ADI, integration | Compiled entry | 2.838× | 1.543× | +83.96% |
| ADI, integration-repeat | Compiled entry | 2.887× | 1.544× | +86.96% |
| Optimization geometric mean, repeat | Compiled entry | 1.226× | 1.194× | +2.68% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, first full suite | 7/15 | 7/15 |
| Switched optimization set, full repeat | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

ADI is the sole changed Object. Its intervals exclude zero on both clocks in all four comparisons. In the first full suite the byte-identical TRMM complete-call worker crossed from 0.790× to 1.080× C. Both aggregate intervals exclude zero in the repeat. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All thirty programs pass strict C qualification and reproduce their preceding output bits in original and decoded form. Independent 4-by-7 and 7-by-10 grids cover scalar tails, different current extents, invalid neighbor reads, empty selections, signed zeros, NaN payloads, infinities, and allocation denial. The linked cases match the error origins, output words and heap counters. [Full qualification](qualification.json) · [Selected row checks](row-edges.json) · [ADI phase checks](phase-edges.json)
