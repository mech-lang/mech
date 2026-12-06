# Consolidate checked selected-row spans

Previous compiler `8075e8cbeb1babde25e95692a63f877b93f2bd67`. The compiler uses the already proven byte lengths to check a non-null, non-wrapping span with one unsigned range predicate. For two admitted spans, subtracting the base addresses gives the distance between the spans in either direction. One unsigned comparison checks disjointness, and zero distance identifies a same-base alias for the existing replayable in-place case. The shape check combines differences in exact descriptor fields.

This removes 14 explicit overflow operations from ADI's emitted CLIF. The timed entry has 101,772 code bytes and 14,352 stack bytes. The previous entry had 102,156 code bytes and 14,336 stack bytes. A separate check compared 2,217,642 combinations of bounded spans against the endpoint rules. [Machine-code and arithmetic evidence](span-work.json)

The parity holdout has 15/15 on both clocks in the frozen December 5 measurement. [Frozen parity results](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

| ADI at each boundary | Previous / C | Candidate / C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.0389× | 1.0226× | +1.59% | +0.00% to +3.18% |
| Compiled entry | 1.0469× | 1.0188× | +2.77% | +1.56% to +4.18% |

Four pre-promotion timing matches compare the previous compiler, the faster compiler and strict C using fresh balanced triples. The ADI timing workers were identical across all four matches within each arm. [Pooled ADI](pooled-adi.json) · [Individual and aggregate scores](scores.json)

| Optimization set | Complete-call geomean | Compiled-entry geomean | Complete-call wins | Compiled-entry wins |
| --- | ---: | ---: | ---: | ---: |
| First full match | 0.8953× | 0.8351× | 11/15 | 13/15 |
| Second full match | 0.8779× | 0.8521× | 12/15 | 12/15 |

| Benchmark | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-1d | 1.3188× | 0.9982× |
| gemver | 1.0483× | 0.7034× |
| adi | 1.0381× | 1.0273× |
| fdtd-2d | 0.9881× | 1.0215× |
| jacobi-2d | 0.9663× | 0.8820× |
| syr2k | 0.9560× | 0.8386× |
| floyd-warshall | 0.9464× | 0.9486× |
| ludcmp | 0.9033× | 1.0251× |
| heat-3d | 0.8762× | 0.8549× |
| syrk | 0.8255× | 0.5770× |
| trmm | 0.8000× | 0.6324× |
| symm | 0.7894× | 0.9655× |
| lu | 0.7189× | 0.6679× |
| trisolv | 0.6665× | 0.9236× |
| gesummv | 0.5790× | 0.9197× |

ADI is the sole changed Object and measured worker. All 30 cases pass strict C and match the preceding compiler's output bits in original and decoded form. ADI edge witnesses retain checked behavior for bounded denial, aliasing, signed zero, NaNs and repeated calls. The selected-row witnesses cover two independent neighbor shapes, a same-row dependence, a late NaN and bounded allocation denial. [Qualification](qualification.json) · [ADI edge cases](phase-edges.json) · [Selected-row cases](selected-row-edges.json)
