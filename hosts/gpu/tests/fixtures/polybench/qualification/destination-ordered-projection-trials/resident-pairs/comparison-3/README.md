# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.161× | 1.887× | -38.49% | -41.69% to -36.09% |
| gramschmidt | screen | entry | 1.024× | 1.861× | -44.99% | -46.83% to -42.31% |
| gramschmidt | confirm | whole | 1.185× | 1.890× | -37.31% | -40.85% to -34.97% |
| gramschmidt | confirm | entry | 1.048× | 1.820× | -42.44% | -45.45% to -39.59% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
