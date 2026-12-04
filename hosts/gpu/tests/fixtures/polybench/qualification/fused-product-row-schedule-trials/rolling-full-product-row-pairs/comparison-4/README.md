# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.164× | 1.145× | +1.62% | -10.26% to +14.31% |
| 2mm | screen | entry | 1.951× | 1.683× | +15.97% | +5.92% to +26.99% |
| 2mm | confirm | whole | 1.236× | 1.208× | +2.31% | -11.04% to +11.12% |
| 2mm | confirm | entry | 2.050× | 1.687× | +21.49% | +1.26% to +42.25% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
