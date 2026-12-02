# Seidel-2D versus pinned strict C on Apple Silicon

The accepted Mech compiler executes the 20 sweeps in a single private native phase. Both sampling periods put 99.95% of the compiled-entry samples in that phase. The repeated difference is visible in the actual machine code. A typical interior cell takes 108 Mech instructions and 19 strict C instructions along their successful paths. Instruction counts describe the computation and do not predict a 5.68× runtime improvement.

| Steady-state work per interior cell | Mech | Strict C |
| --- | ---: | ---: |
| Scalar matrix loads | 9 | 3 |
| Matrix stores | 1 | 1 |
| Floating-point adds in source order | 8 | 8 |
| Floating-point divisions | 1 | 1 |
| Integer multiply-adds for matrix addresses | 9 | 0 |
| Compare-and-branch-on-zero instructions | 10 | 0 |
| Total instructions on successful path | 108 | 19 |

Each 40×40 input receives 28,880 updates over its 38×38 interior. The strict C loop keeps the overlapping columns in registers. It also carries the newly computed left neighbor into the next cell, preserving the in-place Gauss–Seidel dependence. The next cell needs three new values, one per row. The C row loop initializes the window once per row. The compact phase rebuilds and checks the one-based coordinates and addresses for all nine neighbors per cell. Its steady path also revisits the sweep state tag and row and column termination conditions.

| Sampling period | Mech samples in numerical phase / all entry samples | C samples in the inner loop / all numerical samples |
| --- | ---: | ---: |
| 127 µs | 10,513 / 10,518 (99.95%) | 4,461 / 4,468 (99.84%) |
| 223 µs | 5,761 / 5,764 (99.95%) | 2,349 / 2,353 (99.83%) |

The PC samples locate the hot region. Instructions can retire or stall in groups, so attributing a particular fraction of elapsed time to a single multiply or bounds check would exceed what the samples establish.

The original and decoded programs both take native header 5 once, exiting at source site 98. The admission proof covers 93 sites and records a single private write at site 87. The native phase uses 844 code bytes and 160 stack bytes. One 12,800-byte payload allocation and one 12,800-byte copy preserve the borrowed input for the entire call. Both program forms produce the same 1,600 cells. The strict C diagnostic compares all cells bit-for-bit before sampling.

A compiler experiment can version the existing private phase on actual geometry and proven induction bounds. Hoist the nine bounds checks and row bases outside the inner loop. Use a three-row rolling window that advances in source order, feeding the value just stored back into the middle-left register, and restart the window for each row. Preserve the ordered additions, division, borders, unique-owner gate and source first-fault behavior. Inputs with incompatible or overflowing bounds should use the existing checked path. Relevant correctness witnesses include zero steps, sizes below the first interior cell, a shortened valid sweep, an oversize sweep, offset entry at the second cell after private ownership is obtained, and unchanged externally borrowed input. First measure whether address construction, reloads and guard branches actually disappear.

## Reproducing the comparison

Run `python3 verify.py` on any host with Python 3. The verifier checks the archive and its individual file digests, maps both hot ranges directly to their Mach-O bytes, and reproduces the two sample tables and instruction counts. The archive includes both disassemblies, four raw PC histograms, the baseline emitted Object, pinned strict C executable, linked range digests, source programs, the runtime sources and matching worker, and source-level counters from both original and decoded forms. Absolute paths in the actor inventory identify the original measurement host. Offline verification uses the files inside the archive.

On Apple Silicon with Rust and Xcode command-line tools installed, `python3 verify.py --native NEW_DIRECTORY` extracts the dossier, rebuilds the two diagnostic actors, checks the linked numerical bytes, and runs both against all 1,600 expected output words. Adding `--sample` also recollects two short PC profiles; use an exclusive diagnostic window. These are diagnostic samples, separate from scored timing comparisons. Preparation, output checks and input restoration lie outside the sampled interval.

The Mech successful interior trace starts at local phase offset 0x48, takes the branch to 0x5c, continues through 0x1f8 and returns via 0x214 and 0x218. The pinned C inner-loop interval is [0x100003800, 0x10000384c). The diagnostic extracts all 148 numerical bytes of the timed C loop, preserving its incoming register values through a short external adapter. The local Mech phase is identified using its symbol and matched bytes.
