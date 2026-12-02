# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 4.072× | 4.650× | -12.44% | -18.87% to -7.66% |
| gramschmidt | screen | entry | 3.988× | 4.206× | -5.19% | -9.72% to +4.98% |
| gramschmidt | confirm | whole | 4.111× | 4.696× | -12.45% | -18.29% to -4.23% |
| gramschmidt | confirm | entry | 4.312× | 4.244× | +1.62% | -6.96% to +6.66% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the prior Gram compiler path. The range test removed 8,120 saved words and introduced 8,960 operand inspections. Both whole-call stages regressed. The compiled-entry confirmation interval includes zero change.
