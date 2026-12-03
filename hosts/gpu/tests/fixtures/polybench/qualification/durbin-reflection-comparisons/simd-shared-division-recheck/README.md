# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.247× | 1.208× | +3.20% | -4.99% to +13.33% |
| durbin | screen | entry | 1.226× | 1.161× | +5.53% | -2.62% to +9.70% |
| durbin | confirm | whole | 1.167× | 1.129× | +3.38% | -4.45% to +10.59% |
| durbin | confirm | entry | 1.258× | 1.258× | +0.00% | -7.12% to +6.48% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
