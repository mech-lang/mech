# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.223× | 1.406× | -13.01% | -17.32% to -3.04% |
| gramschmidt | screen | entry | 1.138× | 1.241× | -8.33% | -11.70% to -2.42% |
| gramschmidt | confirm | whole | 1.231× | 1.347× | -8.59% | -12.23% to -6.47% |
| gramschmidt | confirm | entry | 1.162× | 1.254× | -7.37% | -14.39% to -2.85% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
