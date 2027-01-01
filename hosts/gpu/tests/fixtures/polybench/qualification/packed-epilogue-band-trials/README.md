# Packed epilogues for automatic product row bands

These experiments extend the shared four-row SIMD kernel to two ordered products with fused pointwise epilogues. The first output can stay packed until the next product consumes it. The visible result retains its row-major layout. The original Mech and C programs are unchanged.

Each row pools two fresh confirmations with 24 balanced A/B/C blocks at each boundary. A is the selected compiler at `a2a9201a7bee`. B is the candidate. C is the same strict C control within each matched comparison. Speedup uses the previous ratio divided by the new ratio, minus one.

| Candidate | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| [Packed producer and consumer, 2,112 B frame](compact-frame/pooled-confirmations.json) | Complete call | 1.449× | 1.066× | +35.89% | +25.62% to +45.28% |
| [Packed producer and consumer, 2,112 B frame](compact-frame/pooled-confirmations.json) | Compiled entry | 1.614× | 2.126× | -24.08% | -27.65% to -19.42% |
| [Packed producer and consumer, 8,256 B frame](existing-frame/pooled-confirmations.json) | Complete call | 1.294× | 1.074× | +20.43% | +12.30% to +28.21% |
| [Packed producer and consumer, 8,256 B frame](existing-frame/pooled-confirmations.json) | Compiled entry | 1.593× | 1.946× | -18.13% | -21.41% to -14.31% |
| [Row-major producer and packed consumer](packed-consumer/pooled-confirmations.json) | Complete call | 1.460× | 1.613× | -9.51% | -16.12% to +0.16% |
| [Row-major producer and packed consumer](packed-consumer/pooled-confirmations.json) | Compiled entry | 1.669× | 1.988× | -16.06% | -22.04% to -12.56% |
| [Packed body defined after both entry functions](late-placement/pooled-confirmations.json) | Complete call | 1.368× | 1.300× | +5.19% | -4.23% to +21.30% |
| [Packed body defined after both entry functions](late-placement/pooled-confirmations.json) | Compiled entry | 1.679× | 2.062× | -18.57% | -21.35% to -14.44% |

## Reached numerical work

Packing both products cuts the reached reduction-body instructions from 36,360 to 19,608. The epilogue loops account for another 1,344 and 1,584 instructions respectively. Packing the borrowed input adds 924 instructions, including 176 vector loads and 176 vector stores. Both layouts execute 6,624 ordered vector products and corresponding additions, with the original scalar epilogues. The row-major producer variant removes the packing pass and reaches 29,376 reduction-body instructions.

Original and decoded programs produced identical live-outs and status results over 34 shapes and input patterns under each of three storage policies. This includes bounded allocation, denial, signed zero, NaNs, rounding-sensitive values, empty matrices, tails and shapes that use the original schedule. The 3mm Objects and both timing workers were byte-identical for each tested compiler.

## Executable controls

The two frame reservations differ at the stack adjustment on entry and return. The arithmetic and body size are identical. The larger frame reduced part of the compiled-entry loss.

The linker-signed crossover relinks the two existing kernels in one executable and changes only the call target in the compared linked text. The old kernel within the new executable ran at 2.279× C on compiled entry, compared with 1.567× C for the selected executable. Switching just that call to the packed body recovered 13.39%, bringing it to 2.010× C. The original arithmetic comprises the same 489 instructions in both executable versions. The surrounding entry and linked layout are responsible for the observed reversal. The diagnostic leaves their individual contributions unresolved.

Re-signing exact instruction bytes produced materially different measurements and changed the signing page size and metadata. The official comparisons use the original linker-signed actors and the existing timing boundaries. These controls reproduce reversals with identical arithmetic.

The selected compiler keeps the existing 2mm path. These measurements retain the complete-call gains and the entry regressions for follow-up. Holdouts were untouched.
