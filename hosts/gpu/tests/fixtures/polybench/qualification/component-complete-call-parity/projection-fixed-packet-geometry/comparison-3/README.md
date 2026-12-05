# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.000× | 1.006× | -0.60% | -4.11% to +4.26% |
| gramschmidt | screen | entry | 0.916× | 0.934× | -1.94% | -6.24% to +4.69% |
| gramschmidt | confirm | whole | 1.023× | 1.018× | +0.55% | -4.55% to +4.82% |
| gramschmidt | confirm | entry | 0.933× | 0.927× | +0.68% | -3.16% to +3.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
