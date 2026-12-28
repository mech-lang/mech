# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.994× | 0.898× | +10.65% | +2.59% to +30.02% |
| 3mm | screen | entry | 1.294× | 2.532× | -48.90% | -53.62% to -23.59% |
| 3mm | confirm | whole | 1.071× | 0.845× | +26.76% | +13.27% to +35.89% |
| 3mm | confirm | entry | 1.235× | 2.445× | -49.48% | -53.47% to -34.75% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
