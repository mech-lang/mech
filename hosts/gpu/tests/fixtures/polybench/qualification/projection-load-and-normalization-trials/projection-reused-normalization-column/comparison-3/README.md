# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.302× | 1.266× | +2.90% | -1.88% to +10.41% |
| gramschmidt | screen | entry | 1.146× | 1.122× | +2.19% | -1.07% to +6.59% |
| gramschmidt | confirm | whole | 1.265× | 1.205× | +4.99% | -4.56% to +13.26% |
| gramschmidt | confirm | entry | 1.127× | 1.097× | +2.73% | -1.09% to +5.61% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
