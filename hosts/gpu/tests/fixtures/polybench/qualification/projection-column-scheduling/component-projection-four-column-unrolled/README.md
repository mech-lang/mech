# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 3.094× | 3.479× | -11.09% | -17.02% to -1.45% |
| gramschmidt | screen | entry | 2.485× | 2.689× | -7.57% | -12.97% to -4.07% |
| gramschmidt | confirm | whole | 3.012× | 3.268× | -7.84% | -12.93% to +5.93% |
| gramschmidt | confirm | entry | 2.394× | 2.666× | -10.22% | -14.54% to -6.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The unrolled four-column schedule regressed compiled-entry time in both matched campaigns. Its expanded live set increased stack-vector reloads in the reached projection loop. Continue with bounded row groups.
