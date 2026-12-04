# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.253× | 1.235× | +1.45% | -4.87% to +6.40% |
| gramschmidt | screen | entry | 1.146× | 1.103× | +3.87% | -2.18% to +9.13% |
| gramschmidt | confirm | whole | 1.207× | 1.244× | -2.94% | -7.49% to +4.02% |
| gramschmidt | confirm | entry | 1.139× | 1.115× | +2.19% | -3.15% to +6.77% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
