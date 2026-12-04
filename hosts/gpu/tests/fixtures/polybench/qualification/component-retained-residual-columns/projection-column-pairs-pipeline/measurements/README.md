# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.292× | 1.976× | -34.65% | -38.48% to -29.70% |
| gramschmidt | screen | entry | 1.187× | 1.731× | -31.41% | -38.05% to -29.44% |
| gramschmidt | confirm | whole | 1.201× | 1.884× | -36.24% | -39.19% to -33.35% |
| gramschmidt | confirm | entry | 1.157× | 1.783× | -35.15% | -38.74% to -31.45% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
