# Register-resident rows in an ordered product chain

These 2mm trials stream completed producer dots directly into a pair of output rows. The eligible source graph has a sole-use intermediate and a scalar producer epilogue. The fast path is selected using the validated geometry of complete row pairs and bounded groups of eight columns. The original borrow, shape, source resource checks and compact call boundary still apply.

Both artifact forms agree with the selected worker over 744 edge invocations per variant. The checks include all three supported column counts, empty and odd dimensions, distinct quiet and signaling NaNs, signed zeros and bounded allocation refusal. Only 2mm Objects and timing workers differ among the nine focused programs.

| Reached work per 2mm call | Selected | Initial | Scheduled loads | Carried | Carried and fused | Page-aligned |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Numerical data loads | 8,472 | 6,672 | 6,672 | 6,672 | 6,672 | 6,672 |
| Numerical vector stores | 336 | 192 | 192 | 192 | 192 | 192 |
| Combined load and replicate | 6,624 | 3,168 | 3,168 | 0 | 3,168 | 3,168 |
| Separate broadcasts | 2 | 2 | 2 | 3,170 | 2 | 2 |
| Integer multiplies | 2,496 | 3,248 | 3,248 | 16 | 16 | 16 |
| Integer compares | 1,928 | 1,737 | 1,737 | 9 | 9 | 9 |
| Ordered vector additions | 6,816 | 6,816 | 6,816 | 6,816 | 6,816 | 6,816 |
| Repeated vector frame loads | 0 | 35,024 | 336 | 336 | 336 | 336 |
| Repeated vector frame stores | 0 | 1,512 | 0 | 0 | 0 | 0 |
| Arithmetic frame bytes | 8,256 | 576 | 224 | 224 | 224 | 224 |

In the first trial the backend made all weight vectors live at once. The initial spill traffic stopped that variant before timing. Pinning the ordered update between weight loads removes the repeated accumulator spills. The 336 remaining repeated vector frame reads use the same zero seed slot. Carried addresses remove per-term integer multiplies. Materializing each source-placed broadcast restores the existing AArch64 replicate-load lowering.

## Ordinary timing comparisons

The baseline compiler is `ed1ecdd3753fd6b74968c495da437ddc13a4f92c`. Each row pools two 24-block confirmations with a fresh matched strict C run.

| Trial | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Scheduled weight loads | Complete call | 1.305× | 1.783× | -26.78% | -30.85% to -17.27% |
| Scheduled weight loads | Compiled entry | 1.658× | 2.286× | -27.45% | -29.76% to -25.07% |
| Carried addresses | Complete call | 1.320× | 1.673× | -21.11% | -25.53% to -15.19% |
| Carried addresses | Compiled entry | 1.593× | 2.055× | -22.51% | -25.50% to -19.54% |
| Carried addresses and broadcasts | Complete call | 1.388× | 1.548× | -10.33% | -21.77% to +1.96% |
| Carried addresses and broadcasts | Compiled entry | 1.702× | 2.993× | -43.14% | -50.30% to -25.98% |
| Page-aligned schedule | Complete call | 1.343× | 1.315× | +2.14% | -3.83% to +15.37% |
| Page-aligned schedule | Compiled entry | 1.703× | 1.728× | -1.44% | -9.29% to +6.95% |

## An identical-body call-target comparison

The two diagnostic workers hold byte-identical copies of the selected math in both locations. They share every byte of linked executable text except the one branch instruction that calls one location or the other. Both passed the complete output check. The new executable layout and host code were otherwise the same within each comparison.

| Boundary | First copy / C | Alternate copy / C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.525× | 1.476× | +3.32% | -9.35% to +22.92% |
| Compiled entry | 1.742× | 3.464× | -49.71% | -53.27% to -34.15% |

At the slower compiled-entry location the second product's reached loop header and backedge land on different 16 KiB executable pages. The trace counted 912 visits to that header per call. Both copies keep both reached loops on one page in the complete-call workers. This localizes the entry effect to executable placement. The hardware mechanism remains unresolved.

## Alignment with the same arithmetic bytes

The 4 KiB alignment keeps the short register-resident function on one executable page. The original and decoded bytes and reached work match the naturally placed version. The direct comparison below is a single matched 24-block confirmation between these two placements.

| Boundary | Natural / C | Aligned / C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.544× | 1.351× | +14.29% | -8.94% to +59.46% |
| Compiled entry | 3.033× | 1.589× | +90.92% | +42.87% to +125.00% |

The aligned schedule recovers the compiled-entry loss relative to its naturally placed version. Both comparisons with the selected compiler remain inconclusive. The selected compiler stays in use. Holdout timings played no part in these trials.
