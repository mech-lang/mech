# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.085× | 1.042× | +4.05% | -2.23% to +8.64% |
| gramschmidt | screen | entry | 1.018× | 1.000× | +1.83% | -2.99% to +6.12% |
| gramschmidt | confirm | whole | 1.130× | 1.065× | +6.12% | -3.86% to +12.20% |
| gramschmidt | confirm | entry | 1.006× | 0.958× | +5.06% | +1.21% to +9.76% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
