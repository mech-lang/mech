# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.266× | 1.418× | -10.72% | -16.03% to -1.83% |
| durbin | screen | entry | 1.301× | 1.301× | -0.03% | -9.87% to +5.94% |
| durbin | confirm | whole | 1.195× | 1.208× | -1.03% | -7.13% to +4.43% |
| durbin | confirm | entry | 1.274× | 1.210× | +5.31% | -1.30% to +13.87% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
