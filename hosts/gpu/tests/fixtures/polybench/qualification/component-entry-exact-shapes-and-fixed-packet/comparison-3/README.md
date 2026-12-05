# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.961× | 0.948× | +1.43% | -2.73% to +6.97% |
| 2mm | screen | whole | 0.973× | 0.902× | +7.89% | +1.95% to +14.02% |
| 2mm | screen | entry | 1.217× | 1.169× | +4.13% | -4.13% to +15.46% |
| durbin | screen | entry | 1.113× | 1.113× | +0.00% | -7.10% to +7.75% |
| durbin | confirm | whole | 1.041× | 0.973× | +6.90% | +0.03% to +11.42% |
| 2mm | confirm | whole | 0.973× | 0.883× | +10.21% | +0.05% to +17.88% |
| durbin | confirm | entry | 1.138× | 1.138× | +0.00% | -4.35% to +10.00% |
| 2mm | confirm | entry | 1.140× | 1.105× | +3.13% | -3.87% to +9.68% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
