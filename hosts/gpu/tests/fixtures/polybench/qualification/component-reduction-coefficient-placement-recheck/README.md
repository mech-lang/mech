# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 0.953× | 0.865× | +10.28% | +2.73% to +16.98% |
| correlation | screen | entry | 0.931× | 0.901× | +3.28% | -0.57% to +10.80% |
| correlation | confirm | whole | 0.927× | 0.858× | +8.04% | +0.94% to +16.19% |
| correlation | confirm | entry | 0.936× | 0.902× | +3.82% | +1.61% to +6.67% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent confirmation of the same compiler and workers for the retained placement change.
