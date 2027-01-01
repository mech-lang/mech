# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.287× | 1.299× | -0.92% | -4.94% to +3.98% |
| gramschmidt | screen | entry | 1.157× | 1.157× | +0.00% | -3.14% to +3.19% |
| gramschmidt | confirm | whole | 1.229× | 1.205× | +1.99% | -4.71% to +7.33% |
| gramschmidt | confirm | entry | 1.169× | 1.163× | +0.52% | -4.48% to +6.25% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
