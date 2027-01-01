# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.032× | 1.328× | -22.32% | -29.22% to -16.26% |
| mvt | screen | entry | 0.885× | 0.951× | -6.87% | -13.86% to +0.00% |
| mvt | confirm | whole | 1.066× | 1.433× | -25.59% | -32.98% to -17.52% |
| mvt | confirm | entry | 0.838× | 0.882× | -4.96% | -18.18% to +3.36% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
