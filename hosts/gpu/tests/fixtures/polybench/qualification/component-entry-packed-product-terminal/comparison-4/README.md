# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.874× | 0.754× | +15.89% | +11.10% to +28.77% |
| 3mm | screen | entry | 2.434× | 0.969× | +151.16% | +70.40% to +179.98% |
| 3mm | confirm | whole | 0.888× | 0.682× | +30.19% | +14.54% to +37.71% |
| 3mm | confirm | entry | 2.107× | 1.000× | +110.64% | +82.11% to +172.95% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
