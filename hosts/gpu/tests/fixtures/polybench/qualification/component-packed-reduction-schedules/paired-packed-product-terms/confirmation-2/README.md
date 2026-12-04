# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.280× | 1.317× | -2.84% | -12.59% to +7.63% |
| 2mm | screen | entry | 1.852× | 1.966× | -5.77% | -11.22% to +1.21% |
| 2mm | confirm | whole | 1.151× | 1.443× | -20.24% | -27.04% to -3.53% |
| 2mm | confirm | entry | 2.037× | 2.074× | -1.76% | -6.83% to +5.28% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
