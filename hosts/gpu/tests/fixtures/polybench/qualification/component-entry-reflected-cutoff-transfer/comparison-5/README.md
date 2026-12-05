# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.964× | 0.940× | +2.62% | -2.52% to +7.69% |
| durbin | screen | entry | 1.000× | 1.000× | +0.00% | -4.61% to +6.23% |
| durbin | confirm | whole | 0.988× | 0.936× | +5.52% | -3.88% to +16.59% |
| durbin | confirm | entry | 1.078× | 0.985× | +9.48% | -2.90% to +16.64% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
