# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.936× | 1.321× | -29.16% | -39.66% to -15.19% |
| 3mm | screen | entry | 1.248× | 1.713× | -27.15% | -36.69% to -13.18% |
| 3mm | confirm | whole | 1.080× | 1.448× | -25.44% | -38.09% to -10.19% |
| 3mm | confirm | entry | 1.184× | 1.560× | -24.10% | -31.43% to -15.30% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
