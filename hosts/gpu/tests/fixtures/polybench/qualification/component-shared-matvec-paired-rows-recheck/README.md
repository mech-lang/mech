# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.133× | 2.075× | +2.83% | -11.55% to +11.82% |
| bicg | screen | whole | 1.148× | 1.049× | +9.44% | -0.02% to +17.93% |
| mvt | screen | entry | 1.303× | 1.318× | -1.16% | -9.92% to +13.09% |
| bicg | screen | entry | 1.181× | 1.083× | +9.02% | -3.54% to +18.94% |
| mvt | confirm | whole | 2.048× | 2.032× | +0.79% | -8.97% to +11.66% |
| bicg | confirm | whole | 1.234× | 1.145× | +7.78% | -1.79% to +15.65% |
| mvt | confirm | entry | 1.320× | 1.347× | -2.05% | -12.37% to +17.50% |
| bicg | confirm | entry | 1.147× | 1.147× | +0.00% | -9.43% to +10.47% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the consistent BiCG complete-call speedup. Both matched comparisons use the same accepted and candidate actors. MVT timing is inconclusive, and paired execution removes forward memory instructions in both programs without floating-point spills. All 30 programs qualify in both forms and all eight previous complete-call winners have byte-identical Objects and workers.
