# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.074× | 0.971× | +10.70% | -3.25% to +19.41% |
| bicg | screen | whole | 0.580× | 0.520× | +11.54% | -1.85% to +25.46% |
| mvt | screen | entry | 0.912× | 0.868× | +5.04% | -19.17% to +33.33% |
| bicg | screen | entry | 0.689× | 0.662× | +4.06% | -15.33% to +15.17% |
| mvt | confirm | whole | 1.065× | 1.048× | +1.59% | -15.94% to +11.88% |
| bicg | confirm | whole | 0.611× | 0.555× | +10.03% | -3.87% to +27.62% |
| mvt | confirm | entry | 0.788× | 0.803× | -1.95% | -12.70% to +9.74% |
| bicg | confirm | entry | 0.700× | 0.657× | +6.52% | -6.47% to +16.29% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
