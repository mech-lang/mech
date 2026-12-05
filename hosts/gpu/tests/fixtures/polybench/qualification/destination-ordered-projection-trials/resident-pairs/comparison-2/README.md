# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.175× | 1.885× | -37.69% | -40.25% to -34.60% |
| gramschmidt | screen | entry | 1.024× | 1.855× | -44.78% | -46.42% to -43.42% |
| gramschmidt | confirm | whole | 1.144× | 1.939× | -40.98% | -44.10% to -37.89% |
| gramschmidt | confirm | entry | 1.030× | 1.818× | -43.34% | -44.86% to -40.80% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
