# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.031× | 1.016× | +1.53% | -17.76% to +20.61% |
| bicg | screen | whole | 0.604× | 0.583× | +3.51% | -6.54% to +26.10% |
| mvt | screen | entry | 0.803× | 0.859× | -6.49% | -18.85% to +3.48% |
| bicg | screen | entry | 0.619× | 0.671× | -7.81% | -15.41% to +4.28% |
| mvt | confirm | whole | 1.033× | 1.100× | -6.07% | -13.40% to +7.37% |
| bicg | confirm | whole | 0.617× | 0.585× | +5.36% | -3.52% to +15.31% |
| mvt | confirm | entry | 0.844× | 0.844× | +0.00% | -9.60% to +7.76% |
| bicg | confirm | entry | 0.597× | 0.598× | -0.05% | -8.66% to +15.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
