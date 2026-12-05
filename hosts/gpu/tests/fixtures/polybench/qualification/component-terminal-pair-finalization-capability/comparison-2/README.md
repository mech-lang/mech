# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.071× | 1.125× | -4.76% | -12.08% to +1.65% |
| bicg | screen | whole | 0.621× | 0.529× | +17.38% | +8.25% to +25.96% |
| mvt | screen | entry | 0.851× | 0.836× | +1.76% | -16.11% to +14.37% |
| bicg | screen | entry | 0.608× | 0.622× | -2.19% | -12.94% to +9.05% |
| mvt | confirm | whole | 1.050× | 1.100× | -4.55% | -11.45% to +3.64% |
| bicg | confirm | whole | 0.636× | 0.500× | +27.15% | +12.04% to +47.73% |
| mvt | confirm | entry | 0.937× | 0.843× | +11.11% | -3.73% to +23.02% |
| bicg | confirm | entry | 0.732× | 0.648× | +12.93% | -8.71% to +18.75% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
