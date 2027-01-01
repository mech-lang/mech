# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.126× | 1.861× | -39.49% | -42.39% to -35.74% |
| gramschmidt | screen | entry | 1.049× | 1.748× | -40.00% | -42.41% to -37.69% |
| gramschmidt | confirm | whole | 1.157× | 1.807× | -35.99% | -39.04% to -34.57% |
| gramschmidt | confirm | entry | 1.049× | 1.698× | -38.18% | -40.43% to -34.65% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
