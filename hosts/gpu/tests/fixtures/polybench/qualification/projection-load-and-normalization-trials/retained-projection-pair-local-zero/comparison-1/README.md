# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.277× | 1.229× | +3.85% | -7.39% to +10.67% |
| gramschmidt | screen | entry | 1.212× | 1.143× | +6.00% | -1.48% to +10.49% |
| gramschmidt | confirm | whole | 1.286× | 1.285× | +0.02% | -3.15% to +3.73% |
| gramschmidt | confirm | entry | 1.169× | 1.187× | -1.51% | -4.94% to +3.16% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
