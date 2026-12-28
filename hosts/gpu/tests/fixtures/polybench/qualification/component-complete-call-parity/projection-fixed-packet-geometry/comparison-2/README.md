# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.006× | 1.037× | -2.95% | -10.11% to +2.44% |
| gramschmidt | screen | entry | 0.892× | 0.886× | +0.70% | -5.60% to +5.49% |
| gramschmidt | confirm | whole | 0.982× | 0.994× | -1.21% | -4.08% to +1.22% |
| gramschmidt | confirm | entry | 0.882× | 0.905× | -2.60% | -7.55% to +3.31% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
