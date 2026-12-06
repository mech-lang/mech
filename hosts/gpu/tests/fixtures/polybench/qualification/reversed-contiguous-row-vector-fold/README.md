# Pair contiguous products in checked ordered folds

Previous compiler `eabcbd50d9be26c05040052c8eb106c52f7bdd18`. The compact compiler sees a matrix row paired with a direct one-index walk of a source-typed row or column vector. The current descriptor and range checks admit both spans before the existing ordered SIMD kernel uses them.

Both solve loops now carry two physical addresses. Each packed multiply feeds two scalar additions in term order. The empty and odd-length cases use the same positive-zero seed and ordered arithmetic. Nonfinite sums return to the existing checked computation.

| LUDCMP continuing loop | Previous scalar instructions per term | Current instructions per pair |
| --- | ---: | ---: |
| Forward | 18 | 10 |
| Backward | 19 | 10 |

The recorded solves accumulate 1,560 terms. Their reached loops contain 760 packed pairs and 40 scalar tails. The loop instruction bytes match the sampled workers. The factorization instructions match exactly across both arms. [Executed work](solve-work.json)

Only LUDCMP and TRISOLV Objects and timing workers changed. TRISOLV's existing 640-byte complete-solve kernel matches in both builds. Its source replay also qualifies. [Full identities](integration-repeat/plan.json) · [Checked boundary cases](phase-edges.json)

| LUDCMP, four matched sweeps | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.9145× | 0.8476× | +7.89% | +6.07% to +10.53% |
| Compiled entry | 1.0292× | 0.9367× | +9.88% | +7.32% to +11.61% |

The repeat full match reaches parity on both clocks. All 30 programs pass strict C output qualification and match the preceding compiler bit for bit in original and decoded form. A second 9×9 factorization and solve with both vector orientations also matches an independent ordered calculation. [Full scores](scores.json) · [Suite qualification](qualification.json) · [Alternate geometry](alternate-geometry.json)

| Full optimization sweep | Complete call / C | Compiled entry / C | Complete-call wins | Compiled-entry wins |
| --- | ---: | ---: | ---: | ---: |
| First match | 0.8430× | 0.8305× | 15/15 | 14/15 |
| Second match | 0.8274× | 0.8520× | 15/15 | 15/15 |

## Nine fresh optimization sweeps

Each locked sweep times both compilers and strict C in 24 balanced triples per program and timing boundary. The ratio of medians in each sweep receives equal weight in the geometric pooling. Complete calls use the recorded integer ticks to distinguish ties. The compiled-entry calculation preserves the strict C control's fractional precision. [Planned sweeps](parity-confirmation/plan.json) · [Pooled results](parity-confirmation/pooled.json)

The optimized set records **14/15 complete-call wins and 15/15 compiled-entry wins**.

| Benchmark | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| fdtd-2d | 1.0039× | 0.9828× |
| jacobi-2d | 0.9883× | 0.8754× |
| gemver | 0.9651× | 0.7488× |
| floyd-warshall | 0.9433× | 0.9484× |
| adi | 0.9330× | 0.9306× |
| symm | 0.8942× | 0.8519× |
| jacobi-1d | 0.8860× | 0.8161× |
| heat-3d | 0.8773× | 0.8509× |
| ludcmp | 0.8368× | 0.9338× |
| trisolv | 0.7822× | 0.9951× |
| gesummv | 0.7442× | 0.8900× |
| trmm | 0.7391× | 0.6067× |
| syrk | 0.7158× | 0.7648× |
| syr2k | 0.7148× | 0.8223× |
| lu | 0.6888× | 0.6939× |
| **Geometric mean** | **0.8409×** | **0.8404×** |

FDTD 2D measures 1.0039× in the pooled complete-call results. Its two compiler arms use byte-identical timing workers.

Selection used the optimization set. The parity holdout comparison follows this freeze. [Original parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)
