# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.084× | 1.030× | +5.28% | -2.78% to +8.34% |
| gramschmidt | screen | entry | 1.011× | 0.977× | +3.57% | -1.17% to +7.41% |
| gramschmidt | confirm | whole | 1.078× | 1.036× | +4.05% | -0.56% to +9.10% |
| gramschmidt | confirm | entry | 0.988× | 1.000× | -1.17% | -6.82% to +3.72% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
