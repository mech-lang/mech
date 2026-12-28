# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.835× | 0.813× | +2.76% | -9.54% to +11.49% |
| atax | screen | entry | 1.045× | 0.970× | +7.68% | -0.07% to +17.49% |
| atax | confirm | whole | 0.941× | 0.918× | +2.55% | -4.80% to +17.07% |
| atax | confirm | entry | 0.934× | 1.033× | -9.64% | -15.64% to -0.04% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
