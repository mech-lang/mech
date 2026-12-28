# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.274× | 1.393× | -8.56% | -16.38% to -4.32% |
| gramschmidt | screen | entry | 1.250× | 1.195× | +4.58% | -3.04% to +6.74% |
| gramschmidt | confirm | whole | 1.274× | 1.372× | -7.10% | -13.57% to -0.45% |
| gramschmidt | confirm | entry | 1.193× | 1.193× | +0.00% | -6.44% to +6.25% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
