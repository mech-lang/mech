# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.069× | 1.035× | +3.32% | -7.80% to +14.49% |
| mvt | screen | entry | 0.931× | 0.931× | +0.00% | -11.80% to +3.88% |
| mvt | confirm | whole | 1.194× | 1.227× | -2.62% | -13.19% to +2.80% |
| mvt | confirm | entry | 0.900× | 0.867× | +3.78% | -5.81% to +12.50% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
