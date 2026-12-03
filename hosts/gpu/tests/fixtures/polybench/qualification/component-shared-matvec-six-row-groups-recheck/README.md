# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.037× | 1.909× | +6.70% | -8.47% to +10.75% |
| bicg | screen | whole | 1.022× | 1.022× | +0.00% | -5.28% to +11.85% |
| mvt | screen | entry | 1.483× | 1.534× | -3.37% | -10.62% to +6.98% |
| bicg | screen | entry | 1.028× | 0.971× | +5.89% | +0.00% to +18.02% |
| mvt | confirm | whole | 1.909× | 1.854× | +2.96% | -9.20% to +14.76% |
| bicg | confirm | whole | 1.070× | 1.023× | +4.58% | -1.12% to +14.43% |
| mvt | confirm | entry | 1.509× | 1.339× | +12.70% | +2.32% to +20.49% |
| bicg | confirm | entry | 1.129× | 0.972× | +16.17% | -5.38% to +22.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain proved six-row shared matrix-vector groups after the matched BiCG complete-call speedup and exact source and decoded qualification.
