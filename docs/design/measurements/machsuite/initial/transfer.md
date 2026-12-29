# MachSuite before and after PolyBench tuning

Native compilation and output validation went from **1/7 to 7/7** on the same Mech programs and inputs. The initial measured PolyBench compiler was `58c085a5e508b21766482d5c12c45009d53871f3`. The final compiler was `38373ecb6ea23a8856168c5e5904cca962b362b3`. Both use their own compact runtime at the same prepared-entry timing boundary.

| MachSuite case | Before Mech/C | After Mech/C |
|---|---:|---:|
| `viterbi/viterbi` | Compile failed (`RangeInclusive`) | 37.869× |
| `sort/merge` | Compile failed (`WitnessTypeMismatch`) | 20.993× |
| `bfs/queue` | 12.169× | 12.147× |
| `md/knn` | Compile failed (`MatrixTranspose`) | 9.948× |
| `fft/strided` | Compile failed (`MatrixTranspose`) | 8.965× |
| `nw/nw` | Compile failed (`WitnessTypeMismatch`) | 8.635× |
| `spmv/crs` | Compile failed (`MatrixTranspose`) | 2.411× |

BFS emitted the same Object bytes in both revisions and returned all 266 expected values. Its measured Mech speedup was **0.18%** with a 95% paired bootstrap interval of **-1.34% to +1.21%**. BFS is the one case with a measured before and after runtime.

Each case used 48 fresh matched blocks on the Apple M3. The order was balanced across the starting compiler, final compiler, and Clang for BFS. The remaining cases used a balanced final-compiler and Clang pair. Every measured call was validated. The C comparison used Clang 23.1.4 with `-O3 -mcpu=native -fno-fast-math -ffp-contract=off`.

The archived starting diagnostic driver calls the compact emitter from the original compiler revision. Its hash matches the earlier baseline-coverage receipt. The BFS driver had byte-identical caller source and bindings and linked the runtime from its corresponding compiler commit. The emitted Objects were byte-identical with the same linked entry offset. All six compile errors and raw observations are preserved.

[Machine-readable comparison](transfer.json) · [Paired timings and diagnostics](transfer-evidence.tar.gz) · [Mech and C sources](machsuite-evidence.tar.gz)
