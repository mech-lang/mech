# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.087× | 1.104× | -1.61% | -8.82% to +4.80% |
| bicg | screen | whole | 0.594× | 0.549× | +8.12% | -1.89% to +18.53% |
| mvt | screen | entry | 0.736× | 0.736× | +0.00% | -9.29% to +8.30% |
| bicg | screen | entry | 0.634× | 0.634× | +0.00% | -10.14% to +18.52% |
| mvt | confirm | whole | 1.079× | 1.032× | +4.61% | -4.69% to +20.65% |
| bicg | confirm | whole | 0.629× | 0.595× | +5.71% | -9.00% to +27.65% |
| mvt | confirm | entry | 0.889× | 0.888× | +0.04% | -3.52% to +9.93% |
| bicg | confirm | entry | 0.708× | 0.722× | -1.94% | -11.54% to +8.02% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
