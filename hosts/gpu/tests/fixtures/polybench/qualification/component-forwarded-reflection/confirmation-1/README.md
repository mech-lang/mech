# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.266× | 1.088× | +16.33% | +0.96% to +26.74% |
| durbin | screen | entry | 1.345× | 1.328× | +1.21% | -8.91% to +24.96% |
| durbin | confirm | whole | 1.241× | 1.139× | +8.94% | +1.05% to +16.23% |
| durbin | confirm | entry | 1.328× | 1.279× | +3.85% | -3.80% to +8.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
