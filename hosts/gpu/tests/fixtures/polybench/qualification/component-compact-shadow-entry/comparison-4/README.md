# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.054× | 1.036× | +1.76% | -4.36% to +4.77% |
| gramschmidt | screen | entry | 0.994× | 0.976× | +1.86% | -2.99% to +5.79% |
| gramschmidt | confirm | whole | 1.060× | 1.024× | +3.49% | -1.13% to +9.39% |
| gramschmidt | confirm | entry | 1.042× | 0.976× | +6.79% | +1.23% to +12.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
