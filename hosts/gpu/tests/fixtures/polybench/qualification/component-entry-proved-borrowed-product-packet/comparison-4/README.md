# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.954× | 0.826× | +15.49% | +4.38% to +21.40% |
| 2mm | screen | entry | 1.134× | 1.110× | +2.22% | -2.03% to +9.19% |
| 2mm | confirm | whole | 0.908× | 0.871× | +4.24% | -3.94% to +11.36% |
| 2mm | confirm | entry | 1.077× | 1.110× | -2.99% | -10.37% to +11.40% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
