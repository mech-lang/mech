# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.361× | 1.207× | +12.72% | +2.94% to +33.58% |
| 2mm | screen | entry | 1.714× | 2.024× | -15.30% | -19.03% to -2.37% |
| 2mm | confirm | whole | 1.273× | 1.219× | +4.46% | -5.00% to +11.79% |
| 2mm | confirm | entry | 1.706× | 2.023× | -15.67% | -22.90% to -10.02% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
