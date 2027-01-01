# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.475× | 1.317× | +12.02% | +8.72% to +17.93% |
| gramschmidt | screen | entry | 1.376× | 1.242× | +10.72% | +2.33% to +15.66% |
| gramschmidt | confirm | whole | 1.401× | 1.290× | +8.63% | +0.92% to +15.13% |
| gramschmidt | confirm | entry | 1.319× | 1.241× | +6.32% | -3.64% to +15.31% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
