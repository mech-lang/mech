# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.901× | 0.946× | -4.78% | -11.76% to +3.82% |
| 2mm | screen | entry | 1.203× | 1.155× | +4.13% | -2.03% to +14.33% |
| 2mm | confirm | whole | 1.000× | 1.029× | -2.78% | -8.03% to +8.01% |
| 2mm | confirm | entry | 1.167× | 1.095× | +6.49% | +1.05% to +11.32% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
