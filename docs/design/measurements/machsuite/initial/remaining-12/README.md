# The remaining 12 MachSuite workloads

Ten of the remaining 12 Mech ports produced native objects and matched all C values exactly on both frozen compiler revisions. Together with the original seven cases, this establishes native execution on 17 of the 19 MachSuite workloads. The compiler revisions are `5dbbe82d347d3fd64c3b08de9a89a227fdbda28a` and `38373ecb6ea23a8856168c5e5904cca962b362b3`. All upstream sources and fixtures came from MachSuite `6236e593012cb86b0d2f08d9fb9ba0411ff989b4`.

| Benchmark | Compiled entry Mech/C | Mech speedup | Complete call Mech/C | Mech speedup |
|---|---:|---:|---:|---:|
| Radix sort | 63.363× → 63.328× | +0.06% | 60.951× → 60.805× | +0.24% |
| Stencil 2D | 51.642× → 51.583× | +0.11% | 36.234× → 36.355× | -0.33% |
| AES-256 | 13.734× → 14.000× | -1.90% | 10.879× → 11.205× | -2.90% |
| BFS bulk | 6.771× → 7.055× | -4.02% | 6.725× → 6.812× | -1.28% |
| Stencil 3D | 6.223× → 6.218× | +0.08% | 5.871× → 5.909× | -0.64% |
| SpMV ELLPACK | 4.800× → 4.452× | +7.81% | 4.376× → 3.827× | +14.34% |
| Molecular dynamics grid | 4.114× → 3.705× | +11.04% | 4.132× → 3.768× | +9.68% |
| KMP | 3.442× → 3.440× | +0.04% | 3.392× → 3.399× | -0.22% |
| GEMM blocked | 37.295× → 2.860× | +1204.19% | 37.901× → 2.948× | +1185.82% |
| GEMM ncubed | 0.342× → 0.274× | +24.52% | 0.343× → 0.280× | +22.50% |
| FFT transpose | Compile failed on both builds | — | — | — |
| Backpropagation | Compile failed on both builds | — | — | — |
| **Geometric mean of 10 paired cases** | 8.346× → 6.239× | +33.78% | 7.726× → 5.763× | +34.06% |

Blocked GEMM accounts for most of the aggregate gain. Its compiled entry improved about 13.04×, with payload requests falling from 27,567 to 527. GEMM ncubed was below C at both boundaries, with final 95% upper bounds of 0.277× for entry and 0.285× for the complete call. The aggregate paired intervals are +32.75% to +34.51% for entry and +33.05% to +35.14% for complete calls.

## Qualification and timing

- Every timed comparison uses 48 fresh matched blocks on the Apple M3. For each case and boundary, each of the six before, after, and C orders occurs eight times. The ratios divide medians with a contemporaneous C denominator. The speedup divides the earlier Mech median by the later one. Intervals use 10,000 matched-block resamples.
- The compiled-entry timer starts with input bindings, call storage context, and output slots ready. Complete calls include binding, call-owned storage, execution, and release. C retains its published mutable input/output arrays. Both clocks pause for validation.
- Clang 23.1.4 used `-O3 -mcpu=native -fno-fast-math -ffp-contract=off`. Eleven C kernels passed the pinned fixture and address and undefined behavior sanitizer checks. The radix sort adapter provided one extra integer scratch slot for the kernel's final histogram index. That slot was reached in nine passes on the pinned fixture. The checker compared every sorted cell, including an independent sorted copy, because the upstream checksum uses overflow-prone signed arithmetic.
- The transposed FFT failed native lowering for both compilers. Standalone `math/sin` and `math/cos` probes reproduced the final compiler's missing semantic witness. The benchmark retains its runtime twiddle arithmetic.
- Backpropagation failed source resolution for `math/exp` on both revisions. The strict C `-O0` and `-O3` sanitizer controls both produced identical finite output. Its maximum absolute difference from the shipped reference was 1.8346955335030763.
- The sampled differences for cases with byte-identical emitted Objects include the effect of linking the corresponding revision's runtime and measurement variability. The C kernels are the pinned sources. The Mech sources and inputs were fixed before measured runs.

[Sortable ratios](ratios.csv) · [Results with intervals](results.json) · [Sources, observations, and diagnostics](evidence.tar.gz) · [Original seven-case comparison](../first-compatible/README.md)
