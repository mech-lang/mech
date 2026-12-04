# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.923× | 1.735× | -46.78% | -56.43% to -24.17% |
| 3mm | screen | entry | 2.570× | 1.383× | +85.88% | +21.36% to +111.51% |
| 3mm | confirm | whole | 0.887× | 1.824× | -51.41% | -59.28% to -19.26% |
| 3mm | confirm | entry | 2.073× | 1.355× | +52.99% | +9.10% to +94.44% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
