# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.151× | 1.091× | +5.53% | -5.14% to +16.61% |
| bicg | screen | whole | 0.700× | 0.711× | -1.57% | -18.68% to +4.41% |
| mvt | screen | entry | 0.790× | 0.908× | -13.07% | -21.09% to -2.77% |
| bicg | screen | entry | 0.789× | 0.710× | +11.11% | -5.17% to +26.85% |
| mvt | confirm | whole | 1.107× | 1.107× | +0.00% | -3.23% to +12.89% |
| bicg | confirm | whole | 0.607× | 0.643× | -5.47% | -17.21% to +7.61% |
| mvt | confirm | entry | 0.818× | 0.818× | +0.00% | -10.00% to +7.76% |
| bicg | confirm | entry | 0.639× | 0.639× | +0.00% | -8.06% to +12.50% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
