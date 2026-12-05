# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.870× | 0.842× | +3.27% | -2.19% to +13.90% |
| 2mm | screen | entry | 1.118× | 1.012× | +10.44% | +0.00% to +15.87% |
| 2mm | confirm | whole | 0.926× | 0.852× | +8.74% | +3.10% to +13.33% |
| 2mm | confirm | entry | 1.108× | 1.000× | +10.84% | +2.24% to +19.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
