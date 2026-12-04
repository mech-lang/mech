# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.220× | 1.220× | -0.01% | -3.80% to +2.97% |
| gramschmidt | screen | entry | 1.152× | 1.171× | -1.56% | -6.60% to +3.19% |
| gramschmidt | confirm | whole | 1.245× | 1.216× | +2.46% | -1.98% to +8.78% |
| gramschmidt | confirm | entry | 1.147× | 1.166× | -1.57% | -5.16% to +3.70% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
