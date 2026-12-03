# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 0.957× | 0.934× | +2.46% | -1.37% to +4.97% |
| cholesky | screen | entry | 0.900× | 0.875× | +2.86% | -2.38% to +6.29% |
| cholesky | confirm | whole | 0.997× | 0.970× | +2.77% | -2.65% to +9.50% |
| cholesky | confirm | entry | 0.908× | 0.870× | +4.36% | -1.34% to +7.41% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

An independent schedule reproduced complete calls below C on the same frozen Cholesky workers.
