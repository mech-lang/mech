# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.294× | 1.142× | +13.32% | +1.53% to +32.28% |
| 2mm | screen | entry | 1.885× | 1.885× | +0.01% | -5.30% to +8.65% |
| 2mm | confirm | whole | 1.272× | 1.123× | +13.25% | -2.77% to +19.05% |
| 2mm | confirm | entry | 1.955× | 1.898× | +2.97% | -3.37% to +11.28% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
