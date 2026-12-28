# Strict C complete-call controls

The 30 controls cover 29,482 MINI result cells. Both warm and actual qualification calls matched an independently compiled upstream C reference bit-for-bit. All qualification modes were untimed. Six controls reuse their individually qualified implementations. Private allocations in the other nine allocating controls were filled with two different values in a separate diagnostic binary.

Each measured process first runs an untimed warm-up. Before taking a sample, the control restores caller-owned mutable inputs and flushes the cache. Its first timed segment allocates the output and temporary arrays it owns, then calls the published kernel with its original declarations, data types, argument order and arithmetic. The control checks every visible output cell outside timing. A second timed segment frees any owned buffers. In-place results remain in caller-owned arrays. The process releases caller-owned inputs and snapshots after the call. Each process emits one sample equal to the sum of the measured segments.

The pinned strict C inner comparison takes already allocated arrays, restores inputs, flushes the cache, then measures only the upstream kernel. The two controls therefore have separate executable hashes and timing contracts.

| Case | Read-only input | Caller-owned mutable | Allocated result | Private arrays | Visible results, in order |
| --- | --- | --- | --- | --- | --- |
| 2mm | A, B, C | D | — | tmp | D |
| 3mm | A, B, C, D | — | G | E, F | G |
| adi | — | u | — | v, p, q | u |
| atax | A, x | — | y | tmp | y |
| bicg | A, p, r | — | s, q | — | s, q |
| cholesky | — | A | — | — | A |
| correlation | — | data | corr | mean, stddev | corr |
| covariance | — | data | cov | mean | cov |
| deriche | imgIn | — | imgOut | y1, y2 | imgOut |
| doitgen | C4 | A | — | sum | A |
| durbin | r | — | y | — | y |
| fdtd-2d | _fict_ | ex, ey, hz | — | — | ex, ey, hz |
| floyd-warshall | — | path | — | — | path |
| gemm | A, B | C | — | — | C |
| gemver | u1, v1, u2, v2, y, z | A, x, w | — | — | w |
| gesummv | A, B, x | — | y | tmp | y |
| gramschmidt | — | A, R, Q | — | — | A, R, Q |
| heat-3d | — | A, B | — | — | A |
| jacobi-1d | — | A, B | — | — | A |
| jacobi-2d | — | A, B | — | — | A |
| lu | — | A | — | — | A |
| ludcmp | b | A | x | y | x |
| mvt | A, y_1, y_2 | x1, x2 | — | — | x1, x2 |
| nussinov | seq | table | — | — | table |
| seidel-2d | — | A | — | — | A |
| symm | A, B | C | — | — | C |
| syr2k | A, B | C | — | — | C |
| syrk | A | C | — | — | C |
| trisolv | L, b | — | x | — | x |
| trmm | A | B | — | — | B |

The generator was rebuilt with a separately located copy of the vendor tree. All 30 emitted control C files, 30 complete-call executable fingerprints, and every live output bit matched the frozen cohort. Run `python3 verify-controls.py` to verify the shipped records and actor archive without running a timing experiment.
