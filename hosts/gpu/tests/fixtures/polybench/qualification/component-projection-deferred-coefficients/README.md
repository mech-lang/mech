# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 2.517× | 2.054× | +22.59% | +18.98% to +30.01% |
| gramschmidt | screen | entry | 2.219× | 2.030× | +9.30% | +4.59% to +12.26% |
| gramschmidt | confirm | whole | 2.579× | 2.024× | +27.39% | +18.56% to +49.82% |
| gramschmidt | confirm | entry | 2.317× | 2.000× | +15.86% | +7.43% to +21.54% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained the fixed-column fold, selected copy and shared private finite validation after matched gains.

The fixed norm fold removes 600 repeated reads and 630 reached loop compares per complete call. The selected column path removes 1,800 reached nested-loop compares and preserves all 600 output stores. Raw-word replay checks cover aliased inputs, invalid shapes, denied allocations and nonfinite results.
