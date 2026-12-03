# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.884× | 1.099× | +71.41% | +18.08% to +118.50% |
| 3mm | screen | entry | 1.930× | 1.833× | +5.27% | -1.90% to +13.38% |
| 3mm | confirm | whole | 2.227× | 1.035× | +115.17% | +35.54% to +139.99% |
| 3mm | confirm | entry | 1.786× | 1.667× | +7.14% | -10.00% to +13.72% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Select the four-column SIMD tile for buffered dense product chains after correctness and fresh optimization comparisons.
