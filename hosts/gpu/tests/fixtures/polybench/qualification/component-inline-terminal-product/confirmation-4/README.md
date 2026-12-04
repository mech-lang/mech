# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.869× | 0.642× | +35.20% | +21.53% to +44.91% |
| atax | screen | entry | 1.081× | 0.807× | +33.97% | +20.69% to +44.74% |
| atax | confirm | whole | 0.965× | 0.709× | +36.14% | +20.01% to +48.28% |
| atax | confirm | entry | 1.065× | 0.803× | +32.68% | +17.65% to +45.67% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
