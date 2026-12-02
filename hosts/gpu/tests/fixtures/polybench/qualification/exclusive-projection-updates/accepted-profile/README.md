# Accepted Gram–Schmidt compact entry and strict C profile

The fused projection at source 48 remains the largest directly attributed region of the accepted Mech entry. It accounts for **59.3% and 56.5%** of warm entry samples at the two sampling periods. The paired SIMD residual update is the largest separately identified subregion. Its 20 row updates load the old A values, store the rollback copies, compute the ordered residuals and write A. The samples do not distinguish the incremental cost of maintaining rollback from the cost of those surrounding instructions.

| Share of all samples inside the entry timing boundary | 127 µs period | 223 µs period |
| --- | ---: | ---: |
| Mech in generated code | 94.18% | 93.30% |
| Mech attributed directly to the fused projection, source 48 | 59.26% | 56.55% |
| Paired residual computation, stores and rollback copies | 17.15% | 15.15% |
| Paired ordered dot, A loads and factor reloads | 10.93% | 10.02% |
| Residual finite checks and end of tile | 9.36% | 8.87% |
| Dot finite check | 2.49% | 2.65% |
| Q selected-column publication | 3.66% | 3.48% |
| Checked normalized vector map, source 34 | 7.95% | 8.03% |
| Strict C paired dot and residual loop, share of C entry samples | 77.57% | 77.90% |

The named instruction ranges are disjoint. The source 48 aggregate overlaps the projection subregions. Source 34 is separate. The exceptional journal restore loop received zero samples on this finite input. The denominators were 12,860 and 6,936 Mech entry samples and 22,977 and 12,717 C entry samples.

The accepted compiler is `e337173703`. This diagnostic reuses its exact scored compact Object, the original strict C kernel body and the same finite fixture. Each Mech collection repeats 180,000 warm calls and each C collection repeats 900,000. Actor order reverses for the second sampling period. The profiler attributes program-counter locations within repeated warm entry calls; it does not derive speedups or measure a fresh complete call.

Both profiled processes per actor saved their own live function text, and each verified it again after the run. All 40,628 bytes of loaded Mech code match the linked executable. Its unrelocated instruction words match the scored Object, and the regenerated annotated Object is byte-identical to the scored Object. All 2,664 C kernel bytes match a unique contiguous sequence in the original pinned C executable. The qualification call in each worker checks all 2,100 output words.

Run `python3 verify.py` to verify the archive and recompute the tables from raw histograms. On arm64 Darwin, `python3 verify.py --native` also reruns both numerical qualification calls. The archive includes the native actors, compiler metadata, assembly, exact captured text, raw samples, observer and actor source, and the original collection scripts.
