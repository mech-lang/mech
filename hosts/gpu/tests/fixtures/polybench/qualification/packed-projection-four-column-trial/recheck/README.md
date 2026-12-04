# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.518× | 1.518× | +0.00% | -5.33% to +5.45% |
| gramschmidt | screen | entry | 1.383× | 1.352× | +2.29% | -1.31% to +8.46% |
| gramschmidt | confirm | whole | 1.500× | 1.475× | +1.64% | -5.93% to +7.35% |
| gramschmidt | confirm | entry | 1.436× | 1.309× | +9.72% | +2.73% to +13.75% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
