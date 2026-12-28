# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.293× | 1.269× | +1.88% | -2.91% to +6.67% |
| gramschmidt | screen | entry | 1.190× | 1.141× | +4.30% | -3.59% to +8.06% |
| gramschmidt | confirm | whole | 1.235× | 1.229× | +0.51% | -4.78% to +4.47% |
| gramschmidt | confirm | entry | 1.157× | 1.133× | +2.12% | -2.13% to +7.43% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
