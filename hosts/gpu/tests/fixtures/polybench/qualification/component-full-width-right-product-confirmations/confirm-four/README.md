# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.013× | 0.926× | +9.37% | +4.67% to +19.99% |
| 3mm | screen | entry | 1.224× | 2.500× | -51.03% | -52.74% to -31.76% |
| 3mm | confirm | whole | 1.000× | 0.989× | +1.15% | -11.60% to +19.33% |
| 3mm | confirm | entry | 1.345× | 1.707× | -21.21% | -48.23% to -11.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
