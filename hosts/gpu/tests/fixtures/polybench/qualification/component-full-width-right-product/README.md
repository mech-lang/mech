# Full SIMD rows for a private right product

The compact compiler matches the private right producer of a packed product by operand use. An even admitted width selects a loop with one vector accumulator per adjacent pair. All terms retain their original order, signed-zero behavior and separately rounded F64 operations.

The source and decoded edge workers matched 1,800 invocations across ordinary, bounded and denied heaps. The cases include every admitted width, odd and large fallback widths, empty reductions, invalid geometry, signed zero, and distinct nonfinite values. The other six focused programs retain identical Objects and both linked workers.

| Trial | Boundary | Previous Mech/C | Full rows Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| screen | Complete call | 0.949× | 0.872× | +8.81% | -3.28% to +23.33% |
| screen | Compiled entry | 1.261× | 1.877× | -32.79% | -50.45% to -20.74% |
| confirm | Complete call | 1.043× | 0.902× | +15.53% | +6.55% to +24.84% |
| confirm | Compiled entry | 1.232× | 2.538× | -51.47% | -55.10% to -27.62% |

Each standard 3mm call loads 432 left coefficients in place of 2,832. The reached vector multiplies and ordered additions each total 10,800. There are 3,432 extra matrix vector loads and 518 extra loads of the same zero vector from the stack. The latter appear in the exact reached Object, including outside the changed middle-product loop. The arithmetic body grows from 2,636 to 7,408 bytes. The complete-call improvement confirms with a paired interval above zero. The compiled-entry regression motivates isolation of the wider kernel and a fresh comparison.

Run `python3 measurements/verify.py` to recompute the matched comparisons from the exact worker executables and standard output.
