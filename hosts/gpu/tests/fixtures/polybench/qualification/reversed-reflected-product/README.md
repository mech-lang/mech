# Consume reflected matrices without materializing the triangle

The source proof matches a square comprehension that selects the direct and reflected coordinates of the same matrix on opposite sides of its diagonal. Either stored triangle can supply the coefficients. After validating current geometry, the compact kernel consumes the two physical spans in the original reduction order. It carries the original accumulator across the split and evaluates the closed pointwise epilogue before writing the private result. An unresolved shape, escaping intermediate, or bounded workspace keeps the original checked allocation and execution order.

On SYMM this removes the 400-cell reflected matrix and the 600-cell scaled bias. All 12,000 dot terms stay in source order. Allocation requests fall from three to one and peak payload falls from 9,600 to 4,800 bytes. The epilogue bases bias loads on the current row once and uses seven paired vector loads and stores plus one final vector. The paired-row trial shared right-hand loads but had a higher complete-call ratio than the single-row trial. [Executed work](executed-work.json) · [Layout trials](layout-trials.json)

The wide row schedule keeps each right-hand vector close to its updates. In the selected Object's ordered prefix, that removes the accumulator reload and spill store and reduces the continuing loop from 49 to 44 instructions. Both loop forms still execute 15 vector multiplications and 15 vector additions per term. [Generated code census](register-work.json) · [Warm profiles before](previous-profile.json) and [after](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| SYMM, integration | Complete call | 1.614× | 0.777× | +107.72% |
| SYMM, confirmation | Complete call | 1.604× | 1.029× | +55.93% |
| Optimization geometric mean | Complete call | 1.517× | 1.477× | +2.73% |
| SYMM, integration | Compiled entry | 1.784× | 0.881× | +102.55% |
| SYMM, confirmation | Compiled entry | 1.796× | 0.886× | +102.57% |
| Optimization geometric mean | Compiled entry | 1.479× | 1.401× | +5.54% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 8/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

SYMM beat strict C on both clocks in the full suite and in the matched schedule comparison. Its focused confirmation held the compiled-entry win and measured 1.029× on complete calls. SYMM is the only changed Object. Trisolv entered the compiled-entry win count at 0.979× in this full run with byte-identical workers in the two arms. The parity holdout keeps the frozen reference. [Matched measurements](scores.json) · [Register schedule comparison](register-comparison/plan.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All thirty original and decoded Objects pass strict C qualification and match the preceding compiler's output bits. The linked checks cover both stored triangles, odd and dynamic widths, singleton and empty axes, distinct and aliasing inputs, signed zeros, nonfinite operands, output ownership, bounded failures, and a reflected matrix that escapes. [Qualification](qualification.json) · [SYMM edge checks](phase-edges.json) · [Independent witnesses](independent-witnesses.json)
