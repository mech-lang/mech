# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.245× | 1.227× | +1.45% | -5.57% to +5.56% |
| gramschmidt | screen | entry | 1.133× | 1.139× | -0.52% | -4.20% to +3.24% |
| gramschmidt | confirm | whole | 1.247× | 1.277× | -2.37% | -10.20% to +6.32% |
| gramschmidt | confirm | entry | 1.139× | 1.108× | +2.74% | -1.08% to +7.79% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
