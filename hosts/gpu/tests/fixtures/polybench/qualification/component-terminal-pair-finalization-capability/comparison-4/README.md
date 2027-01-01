# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.056× | 1.188× | -11.12% | -16.94% to -1.63% |
| bicg | screen | whole | 0.612× | 0.577× | +6.07% | -1.97% to +12.99% |
| mvt | screen | entry | 0.921× | 0.857× | +7.42% | -7.96% to +19.19% |
| bicg | screen | entry | 0.667× | 0.667× | +0.05% | -12.99% to +10.62% |
| mvt | confirm | whole | 1.070× | 1.140× | -6.17% | -15.67% to -1.64% |
| bicg | confirm | whole | 0.616× | 0.570× | +8.13% | -8.29% to +26.02% |
| mvt | confirm | entry | 0.831× | 0.846× | -1.79% | -13.39% to +7.66% |
| bicg | confirm | entry | 0.581× | 0.595× | -2.34% | -10.62% to +4.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
