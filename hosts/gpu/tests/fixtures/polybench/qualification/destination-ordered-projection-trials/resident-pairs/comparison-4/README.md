# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.126× | 1.908× | -40.96% | -43.37% to -36.58% |
| gramschmidt | screen | entry | 1.041× | 1.779× | -41.50% | -45.37% to -38.58% |
| gramschmidt | confirm | whole | 1.174× | 1.892× | -37.97% | -42.51% to -35.10% |
| gramschmidt | confirm | entry | 1.061× | 1.878× | -43.50% | -45.48% to -38.88% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
