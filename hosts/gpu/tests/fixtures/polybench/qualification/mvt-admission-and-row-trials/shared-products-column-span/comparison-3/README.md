# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.106× | 0.983× | +12.46% | -3.64% to +17.92% |
| mvt | screen | entry | 0.831× | 0.862× | -3.60% | -10.26% to +8.76% |
| mvt | confirm | whole | 1.180× | 1.148× | +2.81% | -6.54% to +22.73% |
| mvt | confirm | entry | 0.823× | 0.720× | +14.31% | +3.64% to +23.38% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
