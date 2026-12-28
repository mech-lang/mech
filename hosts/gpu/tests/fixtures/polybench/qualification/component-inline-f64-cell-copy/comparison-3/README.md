# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.120× | 0.933× | +20.03% | +11.10% to +26.43% |
| durbin | screen | entry | 1.156× | 1.093× | +5.73% | +1.42% to +16.17% |
| durbin | confirm | whole | 1.105× | 0.947× | +16.64% | +10.62% to +24.35% |
| durbin | confirm | entry | 1.267× | 1.067× | +18.70% | +7.23% to +26.59% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
