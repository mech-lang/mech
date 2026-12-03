# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 1.000× | 0.867× | +15.42% | +1.15% to +26.29% |
| atax | screen | entry | 1.120× | 1.155× | -2.97% | -11.13% to +6.17% |
| atax | confirm | whole | 0.988× | 0.878× | +12.50% | +1.26% to +21.74% |
| atax | confirm | entry | 1.133× | 1.116× | +1.47% | -6.97% to +9.64% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent confirmation using the identical candidate actor and distinct balanced process order.
