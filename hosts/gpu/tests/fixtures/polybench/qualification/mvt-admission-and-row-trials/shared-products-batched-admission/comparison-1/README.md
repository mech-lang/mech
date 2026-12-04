# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.283× | 1.216× | +5.49% | -6.84% to +31.00% |
| mvt | screen | entry | 0.852× | 0.852× | +0.00% | -14.27% to +9.99% |
| mvt | confirm | whole | 1.103× | 1.259× | -12.39% | -17.38% to +0.00% |
| mvt | confirm | entry | 0.869× | 0.836× | +3.95% | -2.02% to +15.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
