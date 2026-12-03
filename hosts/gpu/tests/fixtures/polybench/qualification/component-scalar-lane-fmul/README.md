# ARM64 multiplication by a broadcast scalar

The first experiment selected a scalar-lane instruction for a floating-point multiply with a broadcast right operand. The reached ATAX path removed 228 broadcasts and improved at compiled entry by 8.61%. BiCG removed 294 broadcasts and MVT removed 200. Their individual runtime intervals crossed parity. Every program matched its expected live-outs in both emitted forms.

2mm and GEMM had identical reached linked entry and product-kernel instructions. Only their dynamic fallback changed. A separate reachability check confirmed zero calls into that fallback with the prepared worker’s timing argument. Equal-length executable paths and reversed labels reproduced the opposing timing differences. The executable identity affects the measured distributions. The source of that effect remains unresolved, and the primary run does not establish a numerical kernel speedup or regression for either case.

The compiler experiment continued with the rule for reading an existing vector lane. The broad scalar-to-lane rule is recorded in the exact tested patch.

## The six-case comparisons

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.875× | 2.032× | -7.72% | -13.84% to +5.22% |
| 2mm | screen | whole | 1.308× | 1.308× | +0.02% | -5.72% to +5.26% |
| bicg | screen | whole | 1.129× | 1.118× | +0.95% | -8.33% to +8.51% |
| correlation | screen | whole | 1.012× | 0.975× | +3.79% | +0.00% to +9.26% |
| atax | screen | whole | 0.943× | 0.909× | +3.72% | -8.03% to +20.01% |
| gemm | screen | whole | 0.862× | 0.818× | +5.41% | -1.63% to +10.21% |
| 2mm | screen | entry | 2.350× | 1.687× | +39.27% | +27.28% to +49.60% |
| gemm | screen | entry | 1.039× | 1.361× | -23.64% | -41.27% to -1.67% |
| mvt | screen | entry | 1.446× | 1.323× | +9.29% | -4.09% to +17.86% |
| atax | screen | entry | 1.099× | 1.099× | -0.04% | -8.60% to +12.85% |
| bicg | screen | entry | 1.052× | 1.065× | -1.21% | -9.55% to +8.98% |
| correlation | screen | entry | 0.991× | 1.000× | -0.93% | -4.54% to +8.09% |
| mvt | confirm | whole | 2.130× | 2.167× | -1.68% | -6.85% to +5.24% |
| 2mm | confirm | whole | 1.278× | 1.304× | -2.00% | -11.88% to +4.23% |
| bicg | confirm | whole | 1.046× | 1.103× | -5.15% | -14.84% to +3.18% |
| atax | confirm | whole | 0.988× | 1.051× | -6.04% | -15.05% to +6.65% |
| correlation | confirm | whole | 0.991× | 1.021× | -2.94% | -7.84% to +2.16% |
| gemm | confirm | whole | 0.824× | 0.789× | +4.34% | -4.01% to +12.49% |
| 2mm | confirm | entry | 2.236× | 1.600× | +39.72% | +32.84% to +52.46% |
| gemm | confirm | entry | 0.990× | 1.475× | -32.90% | -39.64% to -8.94% |
| mvt | confirm | entry | 1.403× | 1.313× | +6.85% | -6.76% to +12.21% |
| atax | confirm | entry | 1.146× | 1.065× | +7.56% | -4.55% to +15.80% |
| bicg | confirm | entry | 1.042× | 1.055× | -1.30% | -9.54% to +9.40% |
| correlation | confirm | entry | 1.019× | 0.981× | +3.84% | -5.82% to +7.94% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The broad scalar-broadcast rule improved the reached ATAX compiled entry. 2mm and GEMM changed only in an unentered function and showed opposing linked-image timing effects with identical reached product kernels. This configuration was superseded for selection by the rule for an operand already in a vector lane.
