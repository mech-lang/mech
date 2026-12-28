# PolyBench argument-only loop routes

Previous compiler `aa77496f654a94f40dae61e759dbc20ef544a0f8`. Complete call and compiled entry are matched against their existing strict C controls. The original parity set stays frozen at 15/15 on both clocks. [Frozen parity results](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

After Cranelift simplifies arithmetic, the compiler composes jump arguments through eligible jump-only blocks before allocating registers. Parameters used by later jumps on a unique incoming path are carried into the composed arguments. Reentry and uses of a parameter from a previous loop iteration keep the original definition in place. This runs where the compiler already proves a repeatable checked rectangle.

In exact ADI Objects, the two measured backward sweeps return directly to their headers. Each previously passed 40 words into a transport block and through six further jumps. Scalar frame accesses account for 32.56% and 32.24% of previous compiled-call samples and 20.26% and 20.48% of candidate samples. Both sampling periods measured the Objects used by the timing workers. The static entry grew from 99,860 to 102,156 bytes, and its frame shrank from 14,432 to 14,336 bytes. [Machine-code routes and profiles](reached-adi.json)

| ADI at each boundary | Previous / C | Candidate / C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.2912× | 1.0430× | +23.79% | +22.02% to +25.66% |
| Compiled entry | 1.2946× | 1.0333× | +25.29% | +23.17% to +26.71% |

Four pre-promotion timing matches compare the previous compiler, the faster compiler and strict C using fresh balanced triples. The ADI timing workers were identical across all four matches within each arm. [Pooled ADI](pooled-adi.json) · [Individual and aggregate scores](scores.json)

| Optimization set | Complete-call geomean | Compiled-entry geomean | Complete-call wins | Compiled-entry wins |
| --- | ---: | ---: | ---: | ---: |
| First full match | 0.8915× | 0.8512× | 12/15 | 13/15 |
| Second full match | 0.9098× | 0.8369× | 11/15, 1 tied | 14/15 |

The second full match's Jacobi 2D complete-call medians tie to the timer's precision. Binary floating-point arithmetic produces a ratio one representable value below 1.0 in the archived scorer output. [Parity counts](parity.json)

| Benchmark | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-1d | 1.3337× | 0.8180× |
| gemver | 1.0974× | 0.7950× |
| adi | 1.0749× | 1.0418× |
| jacobi-2d | 1.0000× | 0.8807× |
| fdtd-2d | 0.9882× | 0.9404× |
| floyd-warshall | 0.9472× | 0.9429× |
| trmm | 0.9302× | 0.5924× |
| syr2k | 0.9085× | 0.8221× |
| ludcmp | 0.8888× | 0.9495× |
| heat-3d | 0.8833× | 0.8518× |
| symm | 0.8483× | 0.8915× |
| syrk | 0.8341× | 0.7081× |
| trisolv | 0.7535× | 0.9366× |
| lu | 0.7217× | 0.6508× |
| gesummv | 0.6446× | 0.8631× |

ADI is the sole changed Object and measured worker. The original and decoded Objects pass strict C and match the previous output bits for all 30 cases. ADI edge witnesses cover bounded denial, input aliasing, signed zero, NaNs and repeated calls. Their recorded logical receipts match. [Qualification](qualification.json) · [Checked edge cases](phase-edges.json) · [Argument routing tests](argument-tests.txt)

The final compiler adds two reentry checks. All 60 fully qualified compiled forms, and every complete-call and compiled-entry worker in the four timing batches, are byte-identical to the measured build. The report uses those measurements for the equivalent workers. Eight argument routing tests passed. [Final build identity](final-build-identity.json)
