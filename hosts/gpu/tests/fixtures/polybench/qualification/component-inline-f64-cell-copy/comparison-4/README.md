# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.179× | 0.974× | +21.04% | +14.16% to +31.54% |
| durbin | screen | entry | 1.209× | 1.096× | +10.31% | +4.29% to +19.27% |
| durbin | confirm | whole | 1.192× | 1.000× | +19.23% | +5.17% to +26.43% |
| durbin | confirm | entry | 1.218× | 1.047× | +16.40% | +7.17% to +18.18% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
