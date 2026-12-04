# Retained residual columns in a private projection

Two experiments changed the traversal of a complete, fixed-shape private projection. The unchanged Gram–Schmidt program supplies the timed case. The previous compiler comes from `ebef6f546fc553a4675a81f4ec802306227d1a41`. Each measurement uses 24 fresh balanced previous, trial and strict C triples. The compiled entry starts with inputs and heap prepared. Complete calls include preparation and reclamation. The trials used the optimization set.

| Schedule | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Retained pairs | Complete call | 1.232× | 1.863× | -33.85% | -37.74% to -30.96% |
| Retained pairs | Compiled entry | 1.119× | 1.720× | -34.94% | -38.39% to -29.93% |
| Fused update and next dot | Complete call | 1.201× | 1.884× | -36.24% | -39.19% to -33.35% |
| Fused update and next dot | Compiled entry | 1.157× | 1.783× | -35.15% | -38.74% to -31.45% |

The first schedule retained one residual pair across all earlier pivots. The numerical phase wrote 600 residual cells after removing the intermediate writes, down from 8,700. The root's existing first-column seed copy still runs. The loop kept the residual pair in registers and stored only coefficients between pivots. At the new traversal order each group advances one ordered SIMD accumulator. The current four-column kernel interleaves two. The captured samples put 56–58% of execution in the new residual update and 12–13% in its projection dot.

The second schedule feeds the updated row straight into the next pivot's dot. The stitched loop executed 3,920 SIMD additions and 3,920 SIMD subtractions. Register allocation emitted 2,156 stack stores and 2,352 stack loads in that loop per invocation, including a load for the zero accumulator on each visit. Both trials preserve the original per-dot additions and the pivot order for each residual cell.

Both artifact forms match the exact reference outputs and failure observations on the tested private path. The checks cover partial traversals, signed zeros, nonfinite values, near-zero norms, allocation refusal and retry. Two additional shapes exercise the odd and even widths. The five other measured optimization executables are byte-identical across arms. The compiler retains the earlier projection schedule after both regressions.
