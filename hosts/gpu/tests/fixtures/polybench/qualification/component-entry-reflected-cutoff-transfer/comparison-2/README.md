# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.922× | 0.974× | -5.37% | -12.48% to +0.07% |
| durbin | screen | entry | 0.952× | 0.968× | -1.61% | -6.26% to +6.49% |
| durbin | confirm | whole | 0.987× | 0.909× | +8.57% | +0.03% to +14.27% |
| durbin | confirm | entry | 0.983× | 0.983× | +0.00% | -4.84% to +6.64% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
