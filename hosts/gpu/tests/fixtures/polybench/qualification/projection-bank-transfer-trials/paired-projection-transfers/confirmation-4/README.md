# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.259× | 1.223× | +2.98% | -0.97% to +8.24% |
| gramschmidt | screen | entry | 1.134× | 1.128× | +0.53% | -4.26% to +3.88% |
| gramschmidt | confirm | whole | 1.205× | 1.210× | -0.48% | -5.80% to +5.70% |
| gramschmidt | confirm | entry | 1.191× | 1.191× | -0.01% | -5.59% to +6.05% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
