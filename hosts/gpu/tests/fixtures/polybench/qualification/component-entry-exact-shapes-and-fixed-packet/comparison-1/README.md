# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.986× | 0.944× | +4.41% | +0.03% to +8.86% |
| 2mm | screen | whole | 0.972× | 0.934× | +4.03% | -0.97% to +11.04% |
| 2mm | screen | entry | 1.295× | 1.243× | +4.13% | -2.94% to +12.71% |
| durbin | screen | entry | 1.049× | 1.049× | +0.00% | -7.31% to +4.76% |
| 2mm | confirm | whole | 0.974× | 0.914× | +6.55% | +1.76% to +21.15% |
| durbin | confirm | whole | 0.988× | 0.912× | +8.33% | +1.23% to +19.09% |
| 2mm | confirm | entry | 1.136× | 1.114× | +2.03% | -1.98% to +11.70% |
| durbin | confirm | entry | 1.083× | 1.067× | +1.50% | -6.04% to +3.15% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
