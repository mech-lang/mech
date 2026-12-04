# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.307× | 1.903× | -31.33% | -38.20% to -25.32% |
| gramschmidt | screen | entry | 1.151× | 1.770× | -34.94% | -37.07% to -32.65% |
| gramschmidt | confirm | whole | 1.232× | 1.863× | -33.85% | -37.74% to -30.96% |
| gramschmidt | confirm | entry | 1.119× | 1.720× | -34.94% | -38.39% to -29.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
