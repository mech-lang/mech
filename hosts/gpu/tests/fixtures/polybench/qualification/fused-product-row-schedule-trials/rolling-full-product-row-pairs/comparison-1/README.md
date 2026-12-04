# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.158× | 1.125× | +2.99% | -4.43% to +13.64% |
| 2mm | screen | entry | 1.901× | 1.518× | +25.21% | +5.73% to +47.93% |
| 2mm | confirm | whole | 1.187× | 1.107× | +7.26% | -4.32% to +13.59% |
| 2mm | confirm | entry | 1.895× | 1.419× | +33.58% | +15.70% to +42.60% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
