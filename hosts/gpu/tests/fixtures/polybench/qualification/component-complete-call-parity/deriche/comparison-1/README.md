# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 0.979× | 0.960× | +1.92% | -0.29% to +2.52% |
| deriche | screen | entry | 0.988× | 0.983× | +0.45% | -1.91% to +4.41% |
| deriche | confirm | whole | 0.978× | 0.976× | +0.15% | -1.39% to +1.48% |
| deriche | confirm | entry | 0.990× | 0.974× | +1.58% | -1.42% to +3.72% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
