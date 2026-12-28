# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.099× | 0.926× | +18.70% | +9.68% to +26.39% |
| 2mm | screen | entry | 1.944× | 1.200× | +62.02% | +52.23% to +81.90% |
| 2mm | confirm | whole | 1.247× | 1.009× | +23.57% | +16.00% to +29.41% |
| 2mm | confirm | entry | 1.898× | 1.261× | +50.46% | +40.00% to +55.56% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
