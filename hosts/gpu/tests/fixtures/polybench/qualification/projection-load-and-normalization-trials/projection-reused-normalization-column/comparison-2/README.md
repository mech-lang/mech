# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.259× | 1.193× | +5.56% | +2.02% to +10.19% |
| gramschmidt | screen | entry | 1.156× | 1.126× | +2.66% | -4.59% to +6.91% |
| gramschmidt | confirm | whole | 1.218× | 1.153× | +5.61% | -0.99% to +10.63% |
| gramschmidt | confirm | entry | 1.188× | 1.146× | +3.71% | -1.04% to +8.15% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
