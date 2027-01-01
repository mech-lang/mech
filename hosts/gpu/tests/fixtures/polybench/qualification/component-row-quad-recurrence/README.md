# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 1.017× | 0.973× | +4.53% | -1.00% to +8.10% |
| cholesky | screen | entry | 0.903× | 0.869× | +3.94% | +0.00% to +8.04% |
| cholesky | confirm | whole | 0.983× | 0.953× | +3.18% | +2.11% to +7.13% |
| cholesky | confirm | entry | 0.903× | 0.891× | +1.38% | -3.02% to +4.59% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the proved four-cell prefix sharing after both complete-call confirmations ran below C and the source-order fallback matched bit for bit.

Sharing one ordered prefix across four cells saves 1,464 SIMD loads and 9,438 instructions in the reached shared prefix loops per call. Both Objects retain 10,659 ordered products. The late overflow witness confirms an earlier group commits, the fourth dot of the following group takes its exact source replay, and the resulting output matches both forms of the prior compiler bit for bit.
