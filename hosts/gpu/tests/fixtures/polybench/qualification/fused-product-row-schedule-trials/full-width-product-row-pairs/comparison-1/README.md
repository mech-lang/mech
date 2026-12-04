# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.176× | 1.319× | -10.83% | -22.39% to +1.32% |
| 2mm | screen | entry | 1.894× | 1.648× | +14.98% | +3.30% to +26.55% |
| 2mm | confirm | whole | 1.214× | 1.554× | -21.84% | -32.28% to -4.93% |
| 2mm | confirm | entry | 1.978× | 1.580× | +25.19% | +13.53% to +40.78% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
