# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.054× | 1.115× | -5.42% | -9.69% to +0.56% |
| gramschmidt | screen | entry | 1.006× | 1.000× | +0.60% | -2.40% to +6.16% |
| gramschmidt | confirm | whole | 1.030× | 1.000× | +2.94% | -2.32% to +8.28% |
| gramschmidt | confirm | entry | 1.043× | 0.951× | +9.62% | +3.78% to +14.31% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
