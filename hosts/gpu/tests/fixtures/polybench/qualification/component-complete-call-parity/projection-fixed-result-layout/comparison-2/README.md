# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 0.983× | 0.944× | +4.16% | -2.24% to +8.65% |
| gramschmidt | screen | entry | 0.949× | 0.926× | +2.47% | -4.93% to +5.66% |
| gramschmidt | confirm | whole | 1.000× | 0.927× | +7.93% | +2.37% to +11.10% |
| gramschmidt | confirm | entry | 0.942× | 0.948× | -0.60% | -7.06% to +3.67% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
