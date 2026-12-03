# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.000× | 1.844× | +8.45% | -3.38% to +13.72% |
| mvt | screen | entry | 1.469× | 1.530× | -4.02% | -8.18% to +6.12% |
| mvt | confirm | whole | 1.967× | 1.936× | +1.63% | -12.14% to +15.56% |
| mvt | confirm | entry | 1.425× | 1.561× | -8.76% | -16.36% to -2.10% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Complete-call confirmation reached 1.936× from 1.967× with an interval spanning zero. Compiled-entry confirmation reached 1.561× from 1.425× and the interval confirmed a slowdown. The fused schedule removed both independent result passes. Its final forward tile spilled and reloaded its bias cursor once per row. Compare the next version with a single cursor.
