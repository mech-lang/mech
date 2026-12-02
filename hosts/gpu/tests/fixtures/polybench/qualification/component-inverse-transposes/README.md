# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 2.850× | 2.235× | +27.48% | +25.01% to +28.83% |
| deriche | screen | entry | 2.903× | 2.316× | +25.38% | +24.37% to +26.85% |
| deriche | confirm | whole | 2.851× | 2.272× | +25.47% | +24.61% to +26.72% |
| deriche | confirm | entry | 2.876× | 2.290× | +25.62% | +23.92% to +26.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the transpose proof. Deriche improved in both measurements at both boundaries, and emitted work removed all four transpose passes.
