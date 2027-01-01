# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.235× | 1.163× | +6.23% | -1.98% to +15.37% |
| gramschmidt | screen | entry | 1.166× | 1.025× | +13.78% | +4.44% to +18.78% |
| gramschmidt | confirm | whole | 1.256× | 1.152× | +8.98% | +2.09% to +12.41% |
| gramschmidt | confirm | entry | 1.096× | 1.036× | +5.79% | -1.08% to +10.92% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
