# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.270× | 1.820× | -30.23% | -35.87% to -22.09% |
| 2mm | screen | entry | 2.000× | 1.872× | +6.84% | -1.21% to +13.77% |
| 2mm | confirm | whole | 1.126× | 1.567× | -28.17% | -36.27% to -17.27% |
| 2mm | confirm | entry | 1.872× | 1.907× | -1.83% | -5.42% to +1.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
