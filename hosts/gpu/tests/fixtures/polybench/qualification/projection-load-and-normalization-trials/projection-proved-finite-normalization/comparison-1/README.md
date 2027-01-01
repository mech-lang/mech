# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.253× | 1.277× | -1.89% | -5.67% to +5.44% |
| gramschmidt | screen | entry | 1.169× | 1.121× | +4.31% | -0.54% to +8.99% |
| gramschmidt | confirm | whole | 1.232× | 1.238× | -0.48% | -4.78% to +4.63% |
| gramschmidt | confirm | entry | 1.165× | 1.134× | +2.70% | -1.07% to +7.79% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
