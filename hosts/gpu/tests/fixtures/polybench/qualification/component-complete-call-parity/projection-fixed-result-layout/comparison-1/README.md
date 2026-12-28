# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 0.989× | 0.938× | +5.42% | +1.76% to +9.49% |
| gramschmidt | screen | entry | 0.966× | 1.023× | -5.50% | -10.42% to -1.70% |
| gramschmidt | confirm | whole | 1.005× | 0.954× | +5.38% | +0.59% to +9.87% |
| gramschmidt | confirm | entry | 0.938× | 0.949× | -1.16% | -6.23% to +4.83% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
