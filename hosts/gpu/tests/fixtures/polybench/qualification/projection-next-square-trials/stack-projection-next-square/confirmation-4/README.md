# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.256× | 1.363× | -7.86% | -12.05% to -2.22% |
| gramschmidt | screen | entry | 1.216× | 1.259× | -3.43% | -8.49% to +1.00% |
| gramschmidt | confirm | whole | 1.295× | 1.433× | -9.65% | -14.06% to -3.80% |
| gramschmidt | confirm | entry | 1.187× | 1.187× | +0.01% | -6.38% to +4.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
