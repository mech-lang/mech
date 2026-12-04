# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.191× | 1.095× | +8.72% | +1.61% to +14.84% |
| mvt | screen | entry | 0.815× | 0.861× | -5.36% | -13.74% to +0.00% |
| mvt | confirm | whole | 1.049× | 1.017× | +3.21% | -9.38% to +17.47% |
| mvt | confirm | entry | 0.833× | 0.792× | +5.22% | -8.84% to +17.31% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
