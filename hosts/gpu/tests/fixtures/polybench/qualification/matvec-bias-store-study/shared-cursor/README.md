# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.177× | 2.258× | -3.58% | -11.65% to +3.58% |
| mvt | screen | entry | 1.542× | 1.525× | +1.09% | -10.40% to +9.54% |
| mvt | confirm | whole | 2.163× | 2.050× | +5.52% | -7.37% to +13.72% |
| mvt | confirm | entry | 1.406× | 1.453× | -3.23% | -12.04% to +4.24% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The fixed displacement removed the 80 cursor stack accesses from the prior candidate and retained all 160 result-word traffic removals. Complete-call confirmation reached 2.050× from 2.163× (+5.52%). Compiled-entry confirmation reached 1.453× from 1.406× (−3.23%). Both intervals spanned zero. The forward bias still spent 40 scalar adds where the previous pass issued 20 two-lane adds. Measure the reverse fusion independently.
