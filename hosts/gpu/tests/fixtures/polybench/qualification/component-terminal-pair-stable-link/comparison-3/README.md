# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.106× | 1.088× | +1.66% | -3.21% to +6.81% |
| bicg | screen | whole | 0.639× | 0.567× | +12.65% | +0.05% to +22.63% |
| mvt | screen | entry | 0.822× | 0.871× | -5.60% | -14.49% to +3.83% |
| bicg | screen | entry | 0.597× | 0.611× | -2.34% | -12.50% to +9.11% |
| mvt | confirm | whole | 1.107× | 1.125× | -1.56% | -13.27% to +4.84% |
| bicg | confirm | whole | 0.541× | 0.561× | -3.62% | -11.92% to +14.85% |
| mvt | confirm | entry | 0.803× | 0.833× | -3.58% | -12.04% to +12.06% |
| bicg | confirm | entry | 0.625× | 0.583× | +7.14% | -4.80% to +23.77% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
