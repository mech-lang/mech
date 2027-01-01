# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.508× | 1.556× | -3.07% | -11.32% to +21.40% |
| 2mm | screen | entry | 1.592× | 1.898× | -16.12% | -24.60% to -9.51% |
| 2mm | confirm | whole | 1.318× | 1.309× | +0.70% | -11.11% to +9.32% |
| 2mm | confirm | entry | 1.580× | 1.876× | -15.74% | -21.76% to -10.41% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
