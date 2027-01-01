# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.429× | 1.254× | +13.91% | -0.06% to +31.57% |
| bicg | screen | whole | 0.814× | 0.791× | +2.93% | -5.73% to +23.81% |
| mvt | screen | entry | 1.161× | 0.967× | +20.00% | +5.69% to +38.50% |
| bicg | screen | entry | 0.811× | 0.649× | +25.00% | +8.30% to +52.19% |
| mvt | confirm | whole | 1.482× | 1.172× | +26.46% | +6.55% to +37.75% |
| bicg | confirm | whole | 0.660× | 0.670× | -1.56% | -7.45% to +9.96% |
| mvt | confirm | entry | 1.033× | 0.864× | +19.58% | +7.24% to +30.56% |
| bicg | confirm | entry | 0.774× | 0.577× | +34.13% | +18.58% to +61.20% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
