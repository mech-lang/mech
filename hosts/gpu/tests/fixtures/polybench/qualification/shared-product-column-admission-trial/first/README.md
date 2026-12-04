# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.227× | 1.129× | +8.64% | +0.00% to +21.52% |
| bicg | screen | whole | 0.568× | 0.590× | -3.60% | -18.25% to +20.74% |
| mvt | screen | entry | 0.899× | 0.884× | +1.65% | -6.23% to +16.64% |
| bicg | screen | entry | 0.691× | 0.667× | +3.69% | -1.83% to +13.69% |
| mvt | confirm | whole | 1.259× | 1.173× | +7.30% | +1.31% to +15.94% |
| bicg | confirm | whole | 0.567× | 0.689× | -17.73% | -31.39% to -7.20% |
| mvt | confirm | entry | 1.018× | 0.982× | +3.60% | -13.64% to +15.98% |
| bicg | confirm | entry | 0.619× | 0.632× | -2.10% | -12.50% to +4.20% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
