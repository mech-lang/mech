# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.179× | 1.108× | +6.42% | -9.87% to +11.83% |
| bicg | screen | whole | 0.584× | 0.551× | +6.07% | -7.66% to +20.02% |
| mvt | screen | entry | 0.836× | 0.951× | -12.08% | -18.63% to -3.36% |
| bicg | screen | entry | 0.594× | 0.608× | -2.24% | -10.45% to +9.96% |
| mvt | confirm | whole | 1.016× | 0.904× | +12.47% | -1.53% to +27.27% |
| bicg | confirm | whole | 0.632× | 0.529× | +19.45% | +6.25% to +27.15% |
| mvt | confirm | entry | 0.857× | 0.843× | +1.71% | -9.38% to +18.53% |
| bicg | confirm | entry | 0.636× | 0.649× | -2.02% | -15.08% to +14.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
