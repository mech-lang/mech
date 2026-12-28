# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.385× | 1.330× | +4.17% | -11.14% to +18.41% |
| 2mm | screen | entry | 1.721× | 2.025× | -15.00% | -20.83% to +0.00% |
| 2mm | confirm | whole | 1.365× | 1.490× | -8.38% | -16.46% to +15.82% |
| 2mm | confirm | entry | 1.614× | 1.807× | -10.69% | -18.83% to +11.49% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
