# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.000× | 0.982× | +1.84% | -5.14% to +8.74% |
| gramschmidt | screen | entry | 0.957× | 0.945× | +1.29% | -1.89% to +5.29% |
| gramschmidt | confirm | whole | 0.970× | 0.970× | +0.01% | -4.21% to +6.96% |
| gramschmidt | confirm | entry | 0.922× | 0.928× | -0.63% | -5.51% to +1.32% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
