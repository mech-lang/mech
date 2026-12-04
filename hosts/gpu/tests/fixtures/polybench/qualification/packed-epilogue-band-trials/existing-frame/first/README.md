# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.379× | 1.163× | +18.56% | +0.02% to +37.23% |
| 2mm | screen | entry | 1.600× | 1.823× | -12.25% | -18.00% to -6.58% |
| 2mm | confirm | whole | 1.354× | 1.173× | +15.49% | +5.15% to +28.94% |
| 2mm | confirm | entry | 1.571× | 1.893× | -16.98% | -22.48% to -12.82% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
