# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.404× | 1.183× | +18.69% | +12.20% to +36.31% |
| 2mm | screen | entry | 1.623× | 1.927× | -15.81% | -18.88% to -9.12% |
| 2mm | confirm | whole | 1.236× | 0.984× | +25.58% | +13.33% to +33.36% |
| 2mm | confirm | entry | 1.614× | 2.000× | -19.27% | -23.06% to -12.51% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
