# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 0.962× | 0.976× | -1.39% | -4.54% to +5.81% |
| cholesky | screen | entry | 0.917× | 0.937× | -2.13% | -5.47% to +7.41% |
| cholesky | confirm | whole | 0.983× | 0.953× | +3.19% | -1.39% to +6.95% |
| cholesky | confirm | entry | 0.868× | 0.822× | +5.60% | +0.73% to +9.12% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the ordered SIMD prefix and single pre-store group validation after Cholesky complete calls measured below strict C in both optimization-only confirmations.
