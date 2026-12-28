# Why the smaller lowering stopped scaling

The baseline is `aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc`. The first change, `09764bf44e`, collected admission decisions before any placement or arithmetic change. The 60 decision-enabled MINI and SMALL objects matched the ordinary objects byte for byte. The subsequent changes leave the programs, Cranelift backend and logical visit charges intact.

## What failed first

| Program | First blocking condition at SMALL | Independent constraint discovered after admission | Revised execution |
|---|---|---|---|
| LU, LUDCMP | The replacement planner charged a 115,200 B matrix to its 65,536 B spare-buffer limit. The failed child propagated as a missing common tagged prefix. | The row proof enumerated up to 4,096 cells. SMALL has 14,400. A tagged bank also exceeded the 32 KiB phase budget. | One private matrix with an ordered row update at each pivot. LUDCMP retains its substitution work. |
| Heat 3D | Both 64,000 B maps passed the single-map gate. The two carriers together exceeded the 32 KiB phase frame limit. | The fixed-path finder stopped at 4,096 cells. A separate 16-window bound would also reject 18 individual planes. | Each update has one repeated interior and its own bank. |
| Jacobi 2D | Two 64,800 B carriers exceeded the phase budget. | 8,100 coordinates exceeded exhaustive window discovery. | Guarded geometry, proved boundary seeds and a counted row body. |
| FDTD 2D | Three 38,400 B carriers exceeded the phase budget. | 4,800 coordinates per map exceeded exhaustive window discovery. | Three update regions retain their source ordering. |

[Eligibility, frames and executed work](ELIGIBILITY.md) and the compressed [initial inventory](development.json.gz) include both the first refusal and the alternatives. The original outer diagnostic “no common tagged prefix” alone would have obscured the matrix allocation restriction.

## Proof and storage

The compiler accepts large carrier maps only during compact preparation. A valid map still needs checked shape products, complete bindings, live owners and a proven result or continuation. The planner distinguishes a runtime-owned carrier from stack-local storage. It keeps the existing frame and scratch limits. A phase that cannot afford a spare needs a direct-write proof on **every** map, including geometry for its captured inputs. Pass controls and target support still apply. The generated code stages private owners from the original input, accounts for their capacity, initializes required seeds, and releases unpublished owners on failure. A guard miss can replay the checked native path from the original input. A successful phase publishes only its proved results. This also protects simultaneous reads.

For a masked prefix, the compiler establishes that the inactive cells retain their value. On the active row it splits the proof on empty versus positive prefix and diagonal versus strict upper column. The resulting four path bounds do not grow with the matrix. With pivot i and column j ≥ i, a term k < i reads an earlier cell on the pivot row and a cell in an earlier row. Neither location is in the region being written. Index expressions, strict positive-zero identity, term DAG and epilogue are checked on the entire reached interval. The existing ordered emitter retains the multiplication and addition order. Unsupported dependencies decline this proof.

For a periodic stencil, the compiler splits row, residue and column spans at source comparisons. It proves a uniform path and valid accesses on each product of spans. An old-destination read must refer to the current cell. Identity regions disappear. A period must fit the physical span, and dynamic bindings are checked before mutation. One residue period per flattened axis is supported. The representation has a source-complexity budget of 256 path rectangles and 16 merged regions. The number of physical planes does not consume either budget. Short bounded rows can unroll. Repeated or long rows use a counted vector tile and a remainder. Vector lanes compute independent cells.

| Heat 3D dataset | Flattened matrix | First interior cell (column, row), 1-based | Width × height | Row pitch | Repeats | Expression nodes per region |
|---|---|---|---|---:|---:|---:|
| MINI | 100 × 10 | (2, 12) | 8 × 8 | 10 | 8 | 27 |
| SMALL | 400 × 20 | (2, 22) | 18 × 18 | 20 | 18 | 27 |
| MEDIUM | 1,600 × 40 | (2, 42) | 38 × 38 | 40 | 38 | 27 |

The unequal 23 × 19 × 24 case and the literal radius-two 19 × 24 × 21 case exercise independent axes. Substituting a different runtime pitch preserves every output bit and increases requests from two to six on the checked path. The foreign-cell test declines the private window and chooses an alternating bank. The cross-column prefix test declines ordered row replacement. Those outcomes distinguish failure to establish one optimization from a compilation error.

## Schedule selection

The cost model ranks legal choices. It has no authority to relax arithmetic or admit a load. It estimates vector and address live ranges, excess-register traffic, active and issued lanes, dependency depth, loop control, loads, stores, first fetch and locality on an architecture family. The scores approximate relative cost. Actual instruction throughput and cache behavior depend on the processor. Unknown layouts use a representative tile for cost only.

For streamed column reductions the candidates cover two, four or eight independent columns. An output tile shares the factor load across packs. The [interference comparison](DEVELOPMENT.md) moved the 27 × 39 phase from 712 to 1,100 code bytes at the same 432 B frame. Static packed multiplies rose from 7 to 15 as the emitted body widened. The 9 × 31 object and packet were identical, so it shared every timing. The larger case provides a measured benefit despite code growth. Its entry moved from 2.524× to 1.844× (+36.9%) and complete call from 1.622× to 1.157× (+40.2%). It still has an entry deficit against Clang.

The [estimates and measured object identities](reduction-costs.json) show why the 27-row group chose eight columns. The estimates count full-width rows. The actual active suffix can be shorter. The fixed-factor route handles nine rows before the streaming alternatives are ranked.

| Independent columns | Groups per row | Live vectors | Vector transfers | Cost score |
|---:|---:|---:|---:|---:|
| 2 | 20 | 7 | 2,700 | 2,998 |
| 4 | 11 | 11 | 2,214 | 2,325 |
| 8 | 8 | 19 | 2,052 | 2,107 |

The selected-product estimates and dynamic inner-loop counts below are specific to the measured objects. The work counts come from assembly and reached bounds. They exclude allocation, outer control and publication. The wider object hashes match the frozen compiler. The narrow controls match the prior separate ablations.

| Ordered product | Width | Estimated live vectors / addresses | Score | Reached inner instructions | Packed load bytes | Ordered additions |
|---|---:|---:|---:|---:|---:|---:|
| SYRK | 2 | 8 / 13 | 14,416 | 37,500 | 112,800 | 9,300 |
| SYRK | 4 | 12 / 15 | 8,132 | 25,950 | 96,000 | 9,300 |
| SYR2K | 2 | 11 / 16 | 28,824 | 75,000 | 225,600 | 18,600 |
| SYR2K | 4 | 16 / 18 | 16,252 | 51,900 | 192,000 | 18,600 |

Both wider schedules rank first. This leaves the reviewed MINI objects unchanged. The separately named product-width experiment measures the schedule choice against a narrow build. Its baseline is distinct from the full-suite comparison. The model cannot infer elapsed-time improvements from the count reductions alone. In particular, estimated register pressure does not measure physical reloads after register allocation.

## Scope of the evidence

`MECH_NUMERIC_DECISIONS=1` enables diagnostics during compact emission. `matrix_map_candidates` gives source extents, operation sites, stage and obligations. `compact_phase_admission` records the candidate, selected fallback, frame bounds, actual emitted phase, guarded dimensions and symbolic descriptors. The selected Gram metadata records the alternative costs. The [receipt archive](receipts.json.gz) preserves these alongside uninstrumented object, public host, live-output and linked text digests. A coordinate upper bound in the generic map report describes the original iteration domain. The trace bound and repeated-region descriptors describe proof work. The driver checks all non-diagnostic metadata and object digests. Source-work instrumentation is disabled.

There are remaining restrictions. The new direct-only route covers the proved row and fixed-grid cases. SMALL Gram–Schmidt and Floyd–Warshall still require a safe alternative when direct writes cannot be established for every map. ADI's first-visit mask would require 28,800 B with a 16 KiB scratch cap. Deriche's closed-row generator output alone needs 196,608 B with a 64 KiB local budget. Those two constraints follow from source inspection. The trace does not yet cover every pass. Compiler decisions distinguish invalid geometry, insufficient proof, storage limits, missing support and higher estimated cost where the corresponding pass reports them. Unproved does not imply invalid.
