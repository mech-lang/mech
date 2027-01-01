# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.106× | 0.888× | +24.64% | +7.97% to +49.66% |
| 3mm | screen | entry | 1.254× | 2.305× | -45.60% | -52.67% to -27.01% |
| 3mm | confirm | whole | 0.964× | 0.923× | +4.49% | -0.61% to +10.55% |
| 3mm | confirm | entry | 1.236× | 2.171× | -43.09% | -53.65% to -21.51% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
