# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.306× | 1.306× | +0.00% | -15.45% to +11.58% |
| 2mm | screen | entry | 1.843× | 2.060× | -10.51% | -17.48% to +0.02% |
| 2mm | confirm | whole | 1.261× | 1.225× | +2.95% | -17.94% to +28.26% |
| 2mm | confirm | entry | 1.964× | 2.047× | -4.07% | -12.00% to +3.72% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
