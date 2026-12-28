# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.000× | 1.009× | -0.94% | -5.75% to +5.43% |
| durbin | screen | whole | 1.000× | 0.921× | +8.61% | +2.81% to +13.23% |
| 2mm | screen | entry | 1.178× | 1.166× | +1.03% | -8.74% to +7.30% |
| durbin | screen | entry | 1.117× | 1.100× | +1.53% | -5.69% to +14.80% |
| durbin | confirm | whole | 0.961× | 0.961× | +0.03% | -6.32% to +5.69% |
| 2mm | confirm | whole | 0.982× | 0.926× | +6.05% | +3.83% to +12.24% |
| 2mm | confirm | entry | 1.203× | 1.131× | +6.34% | -0.98% to +12.08% |
| durbin | confirm | entry | 1.065× | 1.081× | -1.47% | -7.42% to +6.15% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
