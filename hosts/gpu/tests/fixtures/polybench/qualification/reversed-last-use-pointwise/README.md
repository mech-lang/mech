# Reuse last-use matrix storage for pointwise operations

Pointwise addition, subtraction, multiplication and division may consume a matrix after its final payload read. The producer must dominate the operation and supply a private numeric result. The current owner must be exclusive, the result must fit the original shape and capacity, and a second matrix operand must have a disjoint span. The original scalar operations retain their operand order in the shared kernel. Bounded heaps follow the source allocation sequence.

The following switched-set programs use fewer payloads. Both forms of all thirty programs match the preceding compiler bit for bit and pass the strict C output checks.

| Program | Payload requests before | Payload requests after | Requested bytes before | Requested bytes after |
|---|---:|---:|---:|---:|
| GEMVER | 11 | 4 | 53,440 | 26,240 |
| SYMM | 5 | 3 | 22,400 | 12,800 |
| SYR2K | 10 | 6 | 67,200 | 38,400 |
| SYRK | 5 | 3 | 36,000 | 21,600 |
| TRMM | 3 | 2 | 12,800 | 8,000 |

| Boundary | Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Complete call | GEMVER | 3.951× | 3.783× | +4.45% |
| Complete call | SYR2K | 1.820× | 1.736× | +4.81% |
| Complete call | SYMM | 1.913× | 1.585× | +20.67% |
| Complete call | TRMM | 1.954× | 1.569× | +24.50% |
| Complete call | SYRK | 1.213× | 1.151× | +5.39% |
| Complete call | Optimization geometric mean | 4.086× | 3.947× | +3.52% |
| Compiled entry | GEMVER | 3.683× | 3.432× | +7.30% |
| Compiled entry | SYMM | 1.782× | 1.804× | -1.27% |
| Compiled entry | SYR2K | 1.789× | 1.703× | +5.07% |
| Compiled entry | TRMM | 1.662× | 1.260× | +31.96% |
| Compiled entry | SYRK | 1.121× | 1.063× | +5.51% |
| Compiled entry | Optimization geometric mean | 4.199× | 4.055× | +3.56% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 2/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

A win requires the unrounded Mech/C median ratio to be below 1.0. TRMM and SYR2K improve on both boundaries in focused and full timings. SYMM gets a confirmed complete-call improvement; its compiled-entry variation overlaps zero. Gemver and SYRK show compiled-entry improvements in both runs. The parity holdout was excluded from timing and selection.

The edge checks cover each changed optimization program in original and decoded form, including matrix input aliasing, malformed shapes, special floating-point inputs and bounded allocation denial. Timing stages use 24 balanced observations each for the previous compiler, current compiler and strict C. Decompress observations alongside the recorded statistics to recompute the ratios with rows from scripts/report-polybench-boundaries.py.
