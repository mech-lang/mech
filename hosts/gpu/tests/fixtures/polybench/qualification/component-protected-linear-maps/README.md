# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 2.273× | 2.236× | +1.67% | +0.49% to +2.46% |
| durbin | screen | whole | 1.567× | 1.408× | +11.24% | +4.60% to +19.22% |
| correlation | screen | whole | 1.413× | 1.303× | +8.45% | +1.73% to +14.81% |
| deriche | screen | entry | 2.310× | 2.268× | +1.87% | +0.49% to +3.16% |
| durbin | screen | entry | 1.692× | 1.554× | +8.91% | +1.87% to +13.41% |
| correlation | screen | entry | 1.460× | 1.460× | -0.01% | -5.48% to +4.95% |
| deriche | confirm | whole | 2.268× | 2.258× | +0.45% | -0.99% to +1.92% |
| durbin | confirm | whole | 1.547× | 1.480× | +4.52% | -0.89% to +10.98% |
| correlation | confirm | whole | 1.398× | 1.374× | +1.73% | -6.51% to +7.89% |
| deriche | confirm | entry | 2.291× | 2.250× | +1.86% | +0.71% to +3.48% |
| durbin | confirm | entry | 1.703× | 1.562× | +9.00% | +2.94% to +15.18% |
| correlation | confirm | entry | 1.443× | 1.476× | -2.23% | -7.38% to +2.56% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The linked scalar-map witness shows exact private result sizing and release before ordinary replay. Grouped projections have precedence, so Gram–Schmidt Object and worker identities match the prior compiler. Across the three changed optimization benchmarks confirmation improved 2.22 percent on complete calls and 2.77 percent at compiled entry. The separate all-15 comparison moved from 1.409× to 1.378× complete and from 1.446× to 1.434× compiled entry. Both all-15 intervals span zero. These results and this decision precede any holdout timing.
