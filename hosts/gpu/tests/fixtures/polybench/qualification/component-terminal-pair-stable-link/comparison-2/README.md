# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 0.967× | 0.983× | -1.59% | -8.15% to +8.87% |
| bicg | screen | whole | 0.629× | 0.517× | +21.69% | +1.86% to +30.34% |
| mvt | screen | entry | 0.765× | 0.781× | -2.06% | -16.07% to +11.95% |
| bicg | screen | entry | 0.676× | 0.605× | +11.67% | +0.00% to +24.36% |
| mvt | confirm | whole | 1.017× | 1.017× | -0.04% | -9.67% to +13.27% |
| bicg | confirm | whole | 0.565× | 0.587× | -3.69% | -13.74% to +26.02% |
| mvt | confirm | entry | 0.790× | 0.823× | -3.91% | -21.29% to +11.46% |
| bicg | confirm | entry | 0.634× | 0.591× | +7.14% | -14.29% to +19.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
