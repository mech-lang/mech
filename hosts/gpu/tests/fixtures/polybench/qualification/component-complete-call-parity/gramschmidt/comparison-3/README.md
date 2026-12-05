# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 0.988× | 1.006× | -1.84% | -8.41% to +6.88% |
| gramschmidt | screen | entry | 0.939× | 0.951× | -1.28% | -5.04% to +3.98% |
| gramschmidt | confirm | whole | 0.982× | 0.994× | -1.21% | -3.00% to +4.98% |
| gramschmidt | confirm | entry | 0.934× | 0.934× | +0.00% | -3.22% to +4.61% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
