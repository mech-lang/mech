# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.818× | 0.827× | -1.13% | -5.39% to +8.85% |
| 2mm | screen | entry | 1.035× | 1.000× | +3.46% | -4.69% to +10.74% |
| 2mm | confirm | whole | 0.825× | 0.816× | +1.16% | -4.38% to +9.11% |
| 2mm | confirm | entry | 1.050× | 1.013× | +3.67% | -2.37% to +7.56% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
