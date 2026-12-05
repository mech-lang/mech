# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.000× | 1.006× | -0.61% | -7.48% to +4.92% |
| gramschmidt | screen | entry | 0.929× | 0.899× | +3.31% | -1.31% to +5.31% |
| gramschmidt | confirm | whole | 1.012× | 0.963× | +5.03% | -1.24% to +7.69% |
| gramschmidt | confirm | entry | 0.922× | 0.946× | -2.49% | -8.55% to +1.97% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
