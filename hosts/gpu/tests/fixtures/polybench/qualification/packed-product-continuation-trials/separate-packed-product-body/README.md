# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.110× | 1.104× | +0.55% | -5.32% to +14.92% |
| 3mm | screen | entry | 1.783× | 1.258× | +41.70% | +30.00% to +52.77% |
| 3mm | confirm | whole | 1.105× | 1.046× | +5.59% | -3.12% to +19.54% |
| 3mm | confirm | entry | 1.713× | 1.246× | +37.50% | +32.49% to +42.66% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
