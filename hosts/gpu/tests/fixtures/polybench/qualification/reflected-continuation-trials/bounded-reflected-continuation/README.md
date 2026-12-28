# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.241× | 1.253× | -0.97% | -12.84% to +12.47% |
| durbin | screen | entry | 1.406× | 1.375× | +2.24% | -6.47% to +10.74% |
| durbin | confirm | whole | 1.173× | 1.185× | -1.03% | -9.16% to +15.93% |
| durbin | confirm | entry | 1.328× | 1.266× | +4.92% | -2.46% to +13.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
