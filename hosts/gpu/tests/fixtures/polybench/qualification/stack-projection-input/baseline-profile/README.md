# Gram–Schmidt instruction sampling on the compact ordinary entry

This diagnostic used the accepted compiler at `e0216ca1c04eac843ffeeb2fc7b53f9dd3041dc8` on the fixed MINI optimization input. The scored Gram Object and its source-annotated re-emission have identical SHA-256 hashes. The strict control ran the byte-identical 2,664-byte machine body extracted from the pinned PolyBench C executable. Each profiled worker checked all 2,100 matrix words against the frozen output before sampling.

| Share of warm ordinary entry or strict kernel | 127 µs sampling | 223 µs sampling |
|---|---:|---:|
| Mech samples in generated code | 89.45% | 89.23% |
| Mech samples attributed to source site 48, fused pivot transition | 58.63% | 57.58% |
| A scratch-to-owned-output publication loop | 13.90% | 14.10% |
| Q scratch-to-owned-output publication loop | 2.78% | 2.61% |
| SIMD finite check on updated A | 9.05% | 8.90% |
| SIMD finite check on projection | 2.21% | 2.39% |
| Strict C samples in paired-column projection/update machine loop | 77.86% | 77.28% |

The four rows on publication and finite checks cover disjoint instructions within site 48. Together they account for approximately 28% of the entire warm Mech entry. The entire entry includes external helper calls. The code stages the new A, R and Q data privately until the transition has passed every arithmetic/geometry check. This keeps the old matrix state available for replay. Any replacement that writes directly to working storage must preserve that behavior for aliased inputs, zero/nonfinite norms and allocation failure.

Both strict C and Mech compute 600 squared norm terms, 600 divisions, 435 projections with 20 ordered terms each and 8,700 residual updates. Both native bodies use separate multiply and add and vectorize adjacent independent columns. The C control has initialized A/R/Q buffers and can modify all three in place. The Mech ordinary entry takes three borrowed matrices and returns an owned result. The profile measured one whole compiled call with descriptors/heap already prepared and release outside the sampled stage. The scored whole entry includes descriptor setup, output handling and ownership cleanup. Gram has no direct caller-storage kernel in this freeze.

The sample signals use wall-clock intervals while the sole worker repeatedly executes hot calls. Worker order is reversed between intervals. Stage-one Mech samples number 15,617 and 8,508; C samples number 22,749 and 12,669. Runtime and cold latency can have different distributions. Offset sampling gives statistical region attribution. The fraction of PCs in a region does not predict the end-to-end improvement from replacing it.

`profile-data.tar.xz` contains both linked arm64 Darwin workers, the Object, strict kernel bytes, annotated source and code maps, complete histograms, per-period results, and native source for the samplers. Use `shasum -a 256 -c SHA256SUMS`, `tar -xf profile-data.tar.xz`, then `python3 analyze-profile.py` and `python3 spans.py` to reproduce the attribution. Each archived native worker can run its 2,100-word numeric assertion with `./compact-profile 1 39412 199` or `./strict-profile 1 2664 199`. `prepare-profile.py` records the original build recipe and local source locations.
