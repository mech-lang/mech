# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.285× | 1.160× | +10.75% | -3.11% to +20.06% |
| bicg | screen | whole | 0.607× | 0.667× | -8.92% | -18.63% to +0.04% |
| mvt | screen | entry | 0.853× | 0.838× | +1.77% | -6.87% to +16.02% |
| bicg | screen | entry | 0.720× | 0.681× | +5.83% | -9.46% to +19.62% |
| mvt | confirm | whole | 1.276× | 1.224× | +4.22% | -4.26% to +17.40% |
| bicg | confirm | whole | 0.604× | 0.681× | -11.27% | -14.29% to +3.25% |
| mvt | confirm | entry | 0.828× | 0.906× | -8.61% | -13.81% to +10.04% |
| bicg | confirm | entry | 0.597× | 0.611× | -2.29% | -14.84% to +12.41% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
