# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 0.977× | 0.926× | +5.51% | +1.21% to +8.88% |
| gramschmidt | screen | entry | 0.942× | 0.930× | +1.24% | -1.26% to +3.78% |
| gramschmidt | confirm | whole | 0.983× | 0.942× | +4.27% | +0.59% to +6.19% |
| gramschmidt | confirm | entry | 0.943× | 0.920× | +2.46% | -1.24% to +7.41% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
