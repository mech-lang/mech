# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.036× | 1.077× | -3.87% | -9.03% to +3.41% |
| gramschmidt | screen | entry | 0.994× | 0.970× | +2.49% | +0.00% to +6.93% |
| gramschmidt | confirm | whole | 1.054× | 1.036× | +1.72% | -3.95% to +5.31% |
| gramschmidt | confirm | entry | 1.006× | 0.957× | +5.07% | -0.61% to +12.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
