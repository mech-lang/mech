# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.274× | 1.220× | +4.37% | -2.87% to +9.81% |
| gramschmidt | screen | entry | 1.122× | 1.165× | -3.66% | -7.21% to +3.23% |
| gramschmidt | confirm | whole | 1.226× | 1.201× | +2.02% | -2.03% to +5.12% |
| gramschmidt | confirm | entry | 1.145× | 1.121× | +2.14% | -3.23% to +6.67% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
