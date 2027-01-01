# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.089× | 1.107× | -1.63% | -6.42% to +11.44% |
| bicg | screen | whole | 0.589× | 0.516× | +14.31% | +3.98% to +29.55% |
| mvt | screen | entry | 0.836× | 0.820× | +1.97% | -8.95% to +9.98% |
| bicg | screen | entry | 0.634× | 0.648× | -2.19% | -12.09% to +8.77% |
| mvt | confirm | whole | 1.102× | 1.085× | +1.57% | -6.23% to +12.44% |
| bicg | confirm | whole | 0.598× | 0.609× | -1.76% | -16.57% to +24.55% |
| mvt | confirm | entry | 0.828× | 0.813× | +1.85% | -11.11% to +16.98% |
| bicg | confirm | entry | 0.600× | 0.587× | +2.29% | -10.40% to +16.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
