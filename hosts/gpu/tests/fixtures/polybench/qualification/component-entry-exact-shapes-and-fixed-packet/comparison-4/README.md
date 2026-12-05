# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.009× | 0.919× | +9.84% | +3.73% to +19.15% |
| durbin | screen | whole | 0.949× | 0.898× | +5.69% | -2.73% to +11.42% |
| 2mm | screen | entry | 1.275× | 1.225× | +4.06% | -7.66% to +10.65% |
| durbin | screen | entry | 1.032× | 1.048× | -1.49% | -7.60% to +3.11% |
| durbin | confirm | whole | 1.000× | 1.000× | +0.00% | -7.64% to +4.29% |
| 2mm | confirm | whole | 0.990× | 0.943× | +5.04% | -3.67% to +12.45% |
| 2mm | confirm | entry | 1.165× | 1.142× | +2.05% | -7.54% to +14.85% |
| durbin | confirm | entry | 1.064× | 1.097× | -2.96% | -7.20% to +4.61% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
