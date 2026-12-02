# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| seidel-2d | screen | whole | 2.463× | 2.418× | +1.88% | +1.59% to +3.52% |
| seidel-2d | screen | entry | 2.473× | 2.417× | +2.32% | +0.02% to +3.71% |
| seidel-2d | confirm | whole | 2.464× | 2.399× | +2.72% | +1.81% to +4.81% |
| seidel-2d | confirm | entry | 2.472× | 2.418× | +2.23% | +0.36% to +3.06% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The window cuts the checked steady path from 108 to 73 instructions. Screen and independent confirmation improved both timing boundaries.
