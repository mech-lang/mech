# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.057× | 1.079× | -2.10% | -21.67% to +10.20% |
| 3mm | screen | entry | 1.763× | 1.314× | +34.19% | +17.97% to +43.62% |
| 3mm | confirm | whole | 0.964× | 1.104× | -12.70% | -21.76% to -2.58% |
| 3mm | confirm | entry | 1.720× | 1.280× | +34.42% | +17.48% to +43.13% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
