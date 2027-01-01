# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.215× | 1.140× | +6.64% | -1.00% to +10.94% |
| gramschmidt | screen | entry | 1.087× | 1.052× | +3.33% | -3.12% to +9.09% |
| gramschmidt | confirm | whole | 1.265× | 1.120× | +12.89% | +3.75% to +18.90% |
| gramschmidt | confirm | entry | 1.095× | 1.077× | +1.67% | -4.72% to +10.57% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
