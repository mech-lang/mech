# Correlation's final allocation chain

The v2 ordinary entry returned the same 784 words on warm and actual calls. Correlation recorded 46 payload requests, 56,928 cumulative bytes, 6,944 initialized bytes copied during growth, and 17,280 peak live payload bytes. Covariance recorded 5 requests, 20,160 cumulative bytes, zero such copy bytes and 13,440 peak bytes. The saved native Objects and the earlier annotated source graphs are byte-identical for each program.

| Correlation work | Requests | Requested bytes |
|---|---:|---:|
| Ten ordinary numeric results through the symmetric product | 10 | 29,120 |
| Deviations guard, site 26 | 1 | 256 |
| Private columns of the final nested map, site 61 | 28 | 7,168 |
| Outer horizontal builder, site 64 | 6 | 14,112 |
| Row-major result, site 34 | 1 | 6,272 |

The component split follows from the verified shape, graph, operator and growth code; the total is measured. The six outer capacities are 28, 56, 112, 224, 448 and 896 F64 cells. Growing these copies 868 existing cells, which exactly accounts for the 6,944 reported bytes. The compiler shares each vector transpose at site 63 without an additional allocation. Appending the 28 columns copies another 784 F64 words into the outer builder; final transposition reads and stores 784 more. The heap growth counter measures only the former 868 cells. Neither byte counts nor allocation counts determine a percentage of runtime.

The earlier compact symmetric-product optimization already removed half of the dot products, from 784 to 406, and is active at site 32. Strict C also skips its 28 diagonal dots, whereas Mech computes them before changing the output diagonal to 1.0. The proposed rule leaves the ordered product, arithmetic, and its exceptional cases intact. Rounds 236/238/243 added fixed-inner-extent rectangles, fixed constant-bound masks (one axis compared with a scalar bound), and same-cell loans backed by scratch. Here both coordinates have current input bounds, the comparison is between axes, and the changed branch merely copies an existing F64 word. The underlying source proof already establishes the provenance and sole consumption of the inner collection and its transpose.

The scratch candidate compares both paths of the scalar CFG under equal/unequal coordinates. The equal path must yield a fixed F64 scalar or a captured F64 word; the unequal path must read the same row/column of the same sole-use, locally materialized numeric matrix. Both ranges are one-based and inclusive, and both runtime extents must exactly cover the source matrix, including its canonical row-major stride. The current bank must be exclusive, live and exactly sized. A bounded allocator enters the old source route before any mutation. The emitter verifies the entire admission before writing a single bit, then writes the minimum of the current axis lengths into the diagonal. The first implementation enables this only on unpartitioned ordinary compact entries. Escaping products, transposed reads, computed replacements and crop/error shapes use ordinary source execution.

For the fixed Correlation input the change should remove all 35 terminal private requests, 27,552 bytes of cumulative reservations, 6,944 bytes of heap-growth copying, the off-diagonal element load/append traversal, and the final matrix transpose. It should leave 11 requests and 29,376 bytes, and write 28 selected F64 cells. Covariance should have no structural change. Symbolic/source evidence supports these predictions. Per-site work instrumentation, linked input variants including bounded denials, and matched timings remain to be run.
