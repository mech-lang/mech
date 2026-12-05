# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.197× | 1.107× | +8.13% | -3.36% to +18.28% |
| bicg | screen | whole | 0.556× | 0.578× | -3.74% | -8.95% to +11.44% |
| mvt | screen | entry | 0.859× | 0.844× | +1.82% | -3.60% to +10.09% |
| bicg | screen | entry | 0.662× | 0.662× | +0.00% | -15.95% to +8.85% |
| mvt | confirm | whole | 1.253× | 1.017× | +23.18% | +0.11% to +27.89% |
| bicg | confirm | whole | 0.666× | 0.620× | +7.38% | -11.07% to +20.69% |
| mvt | confirm | entry | 0.852× | 0.885× | -3.69% | -13.32% to +3.93% |
| bicg | confirm | entry | 0.569× | 0.611× | -6.77% | -13.63% to +4.74% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
