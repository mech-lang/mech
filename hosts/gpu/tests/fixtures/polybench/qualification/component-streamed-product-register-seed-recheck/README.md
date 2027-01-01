# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.977× | 0.910× | +7.38% | -2.34% to +14.34% |
| atax | screen | entry | 1.203× | 1.109× | +8.49% | -1.28% to +18.83% |
| atax | confirm | whole | 0.988× | 0.929× | +6.43% | -2.40% to +13.14% |
| atax | confirm | entry | 1.111× | 1.143× | -2.77% | -9.41% to +5.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
