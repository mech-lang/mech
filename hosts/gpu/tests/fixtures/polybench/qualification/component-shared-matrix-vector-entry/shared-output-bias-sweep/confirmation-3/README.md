# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.189× | 1.207× | -1.54% | -10.62% to +13.77% |
| mvt | screen | entry | 0.885× | 0.852× | +3.83% | -18.67% to +7.97% |
| mvt | confirm | whole | 1.199× | 1.160× | +3.39% | -4.80% to +11.11% |
| mvt | confirm | entry | 0.836× | 0.820× | +2.02% | -14.01% to +20.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
