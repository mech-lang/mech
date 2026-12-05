# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.907× | 0.944× | -3.93% | -10.88% to +0.98% |
| 2mm | screen | entry | 1.180× | 1.156× | +2.08% | -6.96% to +9.94% |
| 2mm | confirm | whole | 0.936× | 0.918× | +1.99% | -2.02% to +5.12% |
| 2mm | confirm | entry | 1.243× | 1.183× | +5.15% | -3.85% to +13.96% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
