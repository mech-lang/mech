# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.934× | 0.760× | +22.85% | +15.36% to +28.96% |
| 3mm | screen | entry | 2.226× | 0.992× | +124.39% | +59.54% to +163.42% |
| 3mm | confirm | whole | 0.964× | 0.806× | +19.54% | +10.54% to +25.41% |
| 3mm | confirm | entry | 1.941× | 1.008× | +92.52% | +56.69% to +170.38% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
