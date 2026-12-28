# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.106× | 1.051× | +5.23% | -5.43% to +11.64% |
| correlation | screen | entry | 1.188× | 1.173× | +1.28% | -5.55% to +7.98% |
| correlation | confirm | whole | 1.148× | 1.070× | +7.31% | -3.02% to +11.82% |
| correlation | confirm | entry | 1.162× | 1.128× | +3.05% | -4.47% to +8.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
