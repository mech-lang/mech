# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.179× | 1.128× | +4.56% | -3.33% to +14.94% |
| durbin | screen | entry | 1.292× | 1.230× | +5.04% | -3.50% to +10.51% |
| durbin | confirm | whole | 1.173× | 1.185× | -1.02% | -6.02% to +10.03% |
| durbin | confirm | entry | 1.340× | 1.259× | +6.43% | -4.63% to +11.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
