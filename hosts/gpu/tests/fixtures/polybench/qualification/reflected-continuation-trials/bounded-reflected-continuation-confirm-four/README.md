# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.208× | 1.122× | +7.62% | -4.14% to +14.56% |
| durbin | screen | entry | 1.322× | 1.290× | +2.49% | -9.49% to +10.48% |
| durbin | confirm | whole | 1.187× | 1.137× | +4.38% | -6.08% to +13.58% |
| durbin | confirm | entry | 1.334× | 1.317× | +1.31% | -2.55% to +7.56% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
