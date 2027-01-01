# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.148× | 1.944× | +10.49% | +3.62% to +22.04% |
| bicg | screen | whole | 1.134× | 1.097× | +3.36% | -4.26% to +13.44% |
| mvt | screen | entry | 1.312× | 1.361× | -3.61% | -12.10% to +8.73% |
| bicg | screen | entry | 0.960× | 0.960× | +0.00% | -13.11% to +5.94% |
| mvt | confirm | whole | 1.918× | 1.688× | +13.61% | +2.83% to +18.41% |
| bicg | confirm | whole | 1.066× | 1.055× | +1.05% | -5.09% to +12.78% |
| mvt | confirm | entry | 1.227× | 1.379× | -11.00% | -19.20% to +1.14% |
| bicg | confirm | entry | 1.042× | 1.055× | -1.25% | -12.91% to +13.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independently confirm the complete-call gain using fresh strict C controls.
