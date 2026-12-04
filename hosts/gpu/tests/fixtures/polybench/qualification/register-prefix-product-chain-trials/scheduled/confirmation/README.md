# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.418× | 1.246× | +13.84% | -1.40% to +36.55% |
| 2mm | screen | entry | 1.674× | 2.162× | -22.56% | -26.35% to -17.76% |
| 2mm | confirm | whole | 1.458× | 1.374× | +6.11% | -8.98% to +20.04% |
| 2mm | confirm | entry | 1.695× | 2.098× | -19.19% | -24.55% to -13.70% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
