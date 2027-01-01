# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.000× | 1.000× | -0.01% | -5.52% to +1.16% |
| gramschmidt | screen | entry | 0.947× | 0.936× | +1.24% | -1.84% to +3.77% |
| gramschmidt | confirm | whole | 0.970× | 0.964× | +0.61% | -4.19% to +3.03% |
| gramschmidt | confirm | entry | 0.958× | 0.928× | +3.20% | -2.54% to +6.54% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
