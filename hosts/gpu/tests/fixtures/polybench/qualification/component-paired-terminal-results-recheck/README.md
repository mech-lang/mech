# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| bicg | screen | whole | 0.911× | 0.800× | +13.86% | -0.03% to +22.84% |
| bicg | screen | entry | 0.900× | 0.799× | +12.61% | +8.69% to +26.96% |
| bicg | confirm | whole | 0.967× | 0.900× | +7.44% | -4.74% to +15.19% |
| bicg | confirm | entry | 1.180× | 0.972× | +21.43% | +11.77% to +32.24% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
