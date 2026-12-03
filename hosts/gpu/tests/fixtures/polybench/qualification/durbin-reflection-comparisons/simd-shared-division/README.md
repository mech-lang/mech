# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.255× | 1.134× | +10.71% | -1.08% to +21.30% |
| durbin | screen | entry | 1.222× | 1.174× | +4.09% | -1.30% to +14.30% |
| durbin | confirm | whole | 1.243× | 1.205× | +3.19% | -5.19% to +15.64% |
| durbin | confirm | entry | 1.359× | 1.313× | +3.54% | -5.61% to +12.48% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
