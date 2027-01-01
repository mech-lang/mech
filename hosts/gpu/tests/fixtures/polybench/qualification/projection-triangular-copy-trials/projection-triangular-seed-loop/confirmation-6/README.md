# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.241× | 1.205× | +3.01% | -1.49% to +7.15% |
| gramschmidt | screen | entry | 1.134× | 1.134× | +0.00% | -4.26% to +3.81% |
| gramschmidt | confirm | whole | 1.217× | 1.199× | +1.50% | -5.15% to +6.58% |
| gramschmidt | confirm | entry | 1.139× | 1.134× | +0.53% | -6.63% to +8.47% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
