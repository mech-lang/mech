# MachSuite after native qualification

The first revision on the first-parent PolyBench history to compile and validate all seven frozen MachSuite ports was `5dbbe82d347d3fd64c3b08de9a89a227fdbda28a`. It introduced the first full thin-host PolyBench qualification. The 918 earlier revisions preceding compact transpose support could not generate the FFT's compact entry. The direct predecessor, `ac6341fd699d5aa65648f783f0935273ab95b1dc`, compiled and validated five of seven. Molecular dynamics and Viterbi failed on floating-point indexed equality and two-dimensional cell access, respectively. All seven cases matched the C outputs at the selected baseline and at the final compiler `38373ecb6ea23a8856168c5e5904cca962b362b3`. The baseline was selected before timing.

| Benchmark | Compiled entry Mech/C | Mech speedup | Complete call Mech/C | Mech speedup |
|---|---:|---:|---:|---:|
| Viterbi | 37.567× → 37.837× | -0.71% | 37.824× → 37.811× | +0.03% |
| Merge sort | 20.880× → 20.848× | +0.16% | 20.905× → 20.788× | +0.56% |
| BFS queue | 12.750× → 12.836× | -0.67% | 12.801× → 12.719× | +0.65% |
| Molecular dynamics KNN | 10.405× → 10.097× | +3.05% | 9.524× → 9.479× | +0.48% |
| Strided FFT | 15.388× → 8.946× | +72.01% | 15.806× → 9.101× | +73.67% |
| Needleman–Wunsch | 8.732× → 8.598× | +1.56% | 7.081× → 6.989× | +1.31% |
| Sparse matrix–vector product | 3.651× → 2.495× | +46.30% | 2.944× → 2.402× | +22.54% |
| Geometric mean | 12.622× → 11.011× | +14.64% | 11.795× → 10.543× | +11.87% |

The speedup estimate divides the before Mech median by the after Mech median. The full-set estimates give each case equal weight. The paired 95% intervals for the aggregate speedups are +13.87% to +16.18% for compiled entry and +11.05% to +12.93% for complete call. FFT and sparse matrix–vector multiplication improved at both boundaries. The runtime's payload requests fell from 200 to 20 in FFT and from nine to one in sparse multiplication. Segments of code or memory traffic beyond those counters can differ between revisions.

## Timing boundaries

- Compiled entry starts with input bindings, heap context, and output slots ready. It includes all numerical and runtime work performed by the entry.
- Complete call starts with caller input arrays ready and charges binding, call-owned storage, execution, and release. The C adapter keeps published in-place input and output buffers where the same arrays serve both roles. It allocates owned output arrays and private scratch within the complete call, including Needleman–Wunsch's score and direction arrays. Both runners take validation outside the timer.
- On an Apple M3, 48 matched blocks interleave Mech before, Mech after, and Clang, with each of the six orders occurring eight times per case and boundary. Ratios divide the Mech median by the contemporaneous Clang median. Paired resampling uses 10,000 draws. The pinned C kernels were compiled by Clang 23.1.4 with `-O3 -mcpu=native -fno-fast-math -ffp-contract=off`. Both C adapters passed output qualification, AddressSanitizer, and UndefinedBehaviorSanitizer.
- The benchmark programs and fixtures are the same as in the original MachSuite holdout. The historical compiler was rebuilt from the pinned Git source with the fixture loader extended to read typed arrays. It reproduced the archived Doitgen and Jacobi 1D Objects byte for byte. The result stores the selection proof and hashes of the measured actors.

[Sortable ratios](ratios.csv) · [Results with confidence intervals](results.json) · [Qualification and timing receipts](evidence.tar.gz) · [Pinned MachSuite and Mech input sources](../machsuite-evidence.tar.gz)
