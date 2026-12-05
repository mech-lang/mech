# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.030× | 1.006× | +2.41% | -2.40% to +6.07% |
| gramschmidt | screen | entry | 0.935× | 0.953× | -1.86% | -3.70% to +5.03% |
| gramschmidt | confirm | whole | 1.018× | 0.982× | +3.61% | -4.15% to +8.65% |
| gramschmidt | confirm | entry | 0.916× | 0.922× | -0.64% | -5.84% to +2.66% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
