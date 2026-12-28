# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 0.976× | 0.988× | -1.23% | -4.76% to +1.82% |
| gramschmidt | screen | entry | 0.963× | 0.963× | +0.02% | -4.42% to +3.12% |
| gramschmidt | confirm | whole | 0.982× | 0.988× | -0.61% | -5.87% to +4.95% |
| gramschmidt | confirm | entry | 0.927× | 0.982× | -5.58% | -8.53% to +0.68% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
