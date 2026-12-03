# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.240× | 1.165× | +6.49% | -1.17% to +13.67% |
| durbin | screen | entry | 1.258× | 1.194× | +5.38% | -2.58% to +9.70% |
| durbin | confirm | whole | 1.297× | 1.189× | +9.05% | +3.25% to +13.67% |
| durbin | confirm | entry | 1.207× | 1.270× | -4.98% | -11.66% to +5.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
