# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.371× | 1.311× | +4.58% | -5.79% to +56.58% |
| 2mm | screen | entry | 1.629× | 1.651× | -1.37% | -18.29% to +11.40% |
| 2mm | confirm | whole | 1.440× | 1.318× | +9.22% | +0.71% to +33.13% |
| 2mm | confirm | entry | 1.712× | 1.775× | -3.52% | -11.84% to +5.79% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
