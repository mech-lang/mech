# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 2.615× | 2.597× | +0.70% | -2.56% to +5.92% |
| gramschmidt | screen | entry | 2.397× | 2.250× | +6.50% | +3.71% to +12.31% |
| gramschmidt | confirm | whole | 2.651× | 2.524× | +5.02% | +1.17% to +11.59% |
| gramschmidt | confirm | entry | 2.464× | 2.356× | +4.60% | -1.45% to +17.16% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent confirmation of the same selected Objects and workers.
