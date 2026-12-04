# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.181× | 0.953× | +23.97% | +14.29% to +28.99% |
| 2mm | screen | entry | 1.952× | 1.229× | +58.82% | +50.96% to +70.85% |
| 2mm | confirm | whole | 1.154× | 0.952× | +21.24% | +13.22% to +32.64% |
| 2mm | confirm | entry | 1.912× | 1.266× | +51.03% | +45.97% to +60.67% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
