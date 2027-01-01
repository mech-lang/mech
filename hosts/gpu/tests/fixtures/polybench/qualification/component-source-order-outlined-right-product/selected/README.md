# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.967× | 1.200× | -19.44% | -45.63% to +1.63% |
| 3mm | screen | entry | 1.289× | 1.477× | -12.71% | -22.92% to +10.35% |
| 3mm | confirm | whole | 1.035× | 1.439× | -28.05% | -53.03% to -4.54% |
| 3mm | confirm | entry | 1.325× | 1.512× | -12.37% | -18.74% to -4.76% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
