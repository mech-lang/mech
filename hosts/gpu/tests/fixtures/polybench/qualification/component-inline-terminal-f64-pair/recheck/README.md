# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.460× | 1.397× | +4.56% | -1.07% to +14.66% |
| bicg | screen | whole | 0.878× | 0.800× | +9.73% | -5.35% to +40.84% |
| mvt | screen | entry | 1.161× | 1.145× | +1.42% | -15.09% to +20.00% |
| bicg | screen | entry | 0.882× | 0.790× | +11.64% | -3.36% to +31.48% |
| mvt | confirm | whole | 1.610× | 1.491× | +7.97% | +1.16% to +22.50% |
| bicg | confirm | whole | 0.776× | 0.755× | +2.81% | -2.72% to +30.60% |
| mvt | confirm | entry | 1.146× | 1.291× | -11.25% | -16.26% to +1.37% |
| bicg | confirm | entry | 0.935× | 0.727× | +28.49% | +4.31% to +43.59% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
