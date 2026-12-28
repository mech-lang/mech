# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.169× | 1.771× | -34.01% | -38.37% to -31.29% |
| gramschmidt | screen | entry | 1.055× | 1.683× | -37.31% | -40.49% to -33.71% |
| gramschmidt | confirm | whole | 1.157× | 1.777× | -34.92% | -37.25% to -31.74% |
| gramschmidt | confirm | entry | 1.068× | 1.747× | -38.87% | -41.31% to -34.76% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
