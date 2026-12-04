# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.280× | 1.099× | +16.43% | +5.23% to +39.30% |
| 2mm | screen | entry | 1.658× | 1.927× | -13.91% | -19.37% to +15.03% |
| 2mm | confirm | whole | 1.321× | 1.202× | +9.93% | -7.17% to +25.87% |
| 2mm | confirm | entry | 1.683× | 2.013× | -16.38% | -21.66% to -8.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
