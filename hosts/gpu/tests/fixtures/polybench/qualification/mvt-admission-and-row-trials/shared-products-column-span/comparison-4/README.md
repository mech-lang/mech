# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.121× | 1.070× | +4.80% | -9.38% to +17.65% |
| mvt | screen | entry | 0.897× | 0.863× | +4.03% | -7.42% to +8.07% |
| mvt | confirm | whole | 1.049× | 1.098× | -4.48% | -16.61% to +4.69% |
| mvt | confirm | entry | 0.853× | 0.809× | +5.54% | -3.28% to +15.42% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
