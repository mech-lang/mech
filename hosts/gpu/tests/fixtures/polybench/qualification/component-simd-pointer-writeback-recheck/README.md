# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.111× | 2.167× | -2.58% | -10.34% to +13.66% |
| cholesky | screen | whole | 1.475× | 1.475× | +0.01% | -3.40% to +5.52% |
| durbin | screen | whole | 1.311× | 1.257× | +4.26% | -7.71% to +11.87% |
| bicg | screen | whole | 1.069× | 1.104× | -3.18% | -10.06% to +13.64% |
| mvt | screen | entry | 1.484× | 1.452× | +2.24% | -6.67% to +9.26% |
| cholesky | screen | entry | 1.385× | 1.392× | -0.47% | -4.43% to +1.82% |
| durbin | screen | entry | 1.300× | 1.367× | -4.86% | -9.54% to +5.11% |
| bicg | screen | entry | 1.153× | 1.180× | -2.32% | -10.83% to +9.75% |
| mvt | confirm | whole | 2.339× | 2.221× | +5.33% | -7.56% to +38.79% |
| cholesky | confirm | whole | 1.579× | 1.527× | +3.38% | -3.15% to +7.65% |
| durbin | confirm | whole | 1.265× | 1.265× | +0.02% | -23.13% to +13.16% |
| bicg | confirm | whole | 1.054× | 1.054× | +0.00% | -16.66% to +6.10% |
| mvt | confirm | entry | 1.366× | 1.466× | -6.82% | -22.09% to +4.98% |
| durbin | confirm | entry | 1.300× | 1.367× | -4.86% | -7.32% to +3.92% |
| cholesky | confirm | entry | 1.331× | 1.322× | +0.70% | -2.32% to +2.38% |
| bicg | confirm | entry | 0.987× | 1.081× | -8.73% | -12.18% to +2.49% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent process order for the exact actors in the first comparison. The primary component records the pooled confirmations and the decision.
