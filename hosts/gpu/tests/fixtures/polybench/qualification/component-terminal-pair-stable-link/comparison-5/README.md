# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.103× | 1.155× | -4.51% | -21.04% to +11.41% |
| bicg | screen | whole | 0.681× | 0.543× | +25.46% | +3.64% to +46.48% |
| mvt | screen | entry | 0.866× | 0.933× | -7.20% | -10.80% to +0.00% |
| bicg | screen | entry | 0.600× | 0.640× | -6.25% | -16.70% to +4.69% |
| mvt | confirm | whole | 0.983× | 0.999× | -1.57% | -7.89% to +12.94% |
| bicg | confirm | whole | 0.543× | 0.489× | +11.10% | -0.10% to +23.90% |
| mvt | confirm | entry | 0.836× | 0.776× | +7.66% | -6.64% to +12.10% |
| bicg | confirm | entry | 0.629× | 0.600× | +4.80% | -10.19% to +19.09% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
