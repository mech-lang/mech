# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 1.510× | 1.039× | +45.30% | +38.78% to +50.95% |
| cholesky | screen | entry | 1.337× | 0.943× | +41.89% | +38.17% to +46.07% |
| cholesky | confirm | whole | 1.503× | 1.059× | +41.89% | +38.27% to +48.70% |
| cholesky | confirm | entry | 1.424× | 0.993× | +43.32% | +37.96% to +49.65% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the checked row schedule after two matched optimization-only campaigns and exact replay qualification.

The native counter records 818 → 170 state visits and 11,058 → 8,778 prefix matrix loads per call. Both exact Objects execute 10,659 ordered products in the private helper. The directed overflow witness reaches an earlier successful pair in the same row, then returns the source-exact result after the second pair takes its ordinary continuation.
