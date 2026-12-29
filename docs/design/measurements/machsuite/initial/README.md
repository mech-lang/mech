# Frozen Mech on the MachSuite holdout

All seven final ports compiled to native Objects and matched every checked value from the Clang reference. The full-set geometric mean was **11.125× C**. All seven 95% intervals were above 1×.

| MachSuite case | Mech/C | 95% interval | Earlier native compile failure |
|---|---:|---:|---|
| `viterbi/viterbi` | 40.160× | 39.630–40.370× | Integer transpose |
| `sort/merge` | 20.903× | 20.486–21.013× | Narrow integer storage and integer transpose |
| `bfs/queue` | 13.167× | 12.896–13.438× | Narrow integer levels and integer transpose |
| `md/knn` | 10.020× | 9.907–10.147× | Narrow integer neighbor indices |
| `fft/strided` | 8.959× | 8.794–9.181× | None |
| `nw/nw` | 8.598× | 8.461–8.677× | Narrow integer storage and integer transpose |
| `spmv/crs` | 2.472× | 2.313–2.578× | Narrow integer index arrays |

The comparison used 48 matched pairs per case on an Apple M3. Each executable made one untimed warm-up call and one timed call with prepared inputs. Ratios divide the Mech median by the Clang median. Intervals resample matched pairs 10,000 times. Clang 23.1.4 used `-O3 -mcpu=native -fno-fast-math -ffp-contract=off`.

The Mech compiler source was frozen at `38373ecb6ea23a8856168c5e5904cca962b362b3`. The typed input adapter reproduced the archived Doitgen and Jacobi 1D Objects byte for byte. Five ports widened integer storage, and four used one-dimensional integer work arrays to avoid native transpose. The original lowering and Object-emission failures are preserved in the bundle.

All seven upstream C kernels qualified under AddressSanitizer and UndefinedBehaviorSanitizer. Merge sort checked every output against the pinned fixture and independently sorted inputs because the upstream checksum overflows. The timed C kernel remains the pinned upstream implementation.

[Machine-readable result](results.json) · [Sortable ratios](ratios.csv) · [Sources, observations, and reproduction](machsuite-evidence.tar.gz)
