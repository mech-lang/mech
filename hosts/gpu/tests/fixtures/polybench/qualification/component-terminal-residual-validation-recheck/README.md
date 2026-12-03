# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 3.119× | 2.317× | +34.62% | +25.01% to +43.34% |
| gramschmidt | screen | entry | 2.430× | 2.515× | -3.38% | -10.00% to +2.44% |
| gramschmidt | confirm | whole | 3.110× | 2.317× | +34.22% | +21.86% to +62.50% |
| gramschmidt | confirm | entry | 2.371× | 2.431× | -2.46% | -11.24% to +3.29% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent confirmation binds the same compiled Objects and the same strict C controls. The complete call gained 34.22%; entry timing remained inconclusive. The primary component records the retained decision.
