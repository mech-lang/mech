# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.239× | 1.245× | -0.47% | -4.21% to +8.18% |
| gramschmidt | screen | entry | 1.133× | 1.109× | +2.18% | -5.12% to +4.94% |
| gramschmidt | confirm | whole | 1.229× | 1.223× | +0.48% | -2.87% to +3.96% |
| gramschmidt | confirm | entry | 1.146× | 1.128× | +1.61% | -4.76% to +9.34% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
