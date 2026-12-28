# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.848× | 0.829× | +2.32% | -5.61% to +13.03% |
| 2mm | screen | entry | 0.988× | 0.953× | +3.69% | -5.65% to +12.48% |
| 2mm | confirm | whole | 0.877× | 0.793× | +10.65% | -1.11% to +14.67% |
| 2mm | confirm | entry | 1.047× | 1.000× | +4.74% | -8.41% to +13.34% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
