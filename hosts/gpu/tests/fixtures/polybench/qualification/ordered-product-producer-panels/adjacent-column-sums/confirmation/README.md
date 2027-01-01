# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.405× | 1.217× | +15.51% | +3.66% to +26.55% |
| 2mm | screen | entry | 1.573× | 2.049× | -23.21% | -28.82% to -17.86% |
| 2mm | confirm | whole | 1.433× | 1.217× | +17.78% | +2.24% to +28.44% |
| 2mm | confirm | entry | 1.621× | 1.989× | -18.50% | -24.39% to -13.95% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
