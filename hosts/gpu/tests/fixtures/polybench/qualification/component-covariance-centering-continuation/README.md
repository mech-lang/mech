# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| covariance | screen | whole | 0.803× | 0.646× | +24.35% | +11.23% to +35.01% |
| covariance | screen | entry | 1.033× | 0.920× | +12.26% | +5.89% to +17.79% |
| covariance | confirm | whole | 0.744× | 0.631× | +17.78% | +5.47% to +25.39% |
| covariance | confirm | entry | 1.033× | 0.859× | +20.32% | +11.48% to +25.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Pooled confirmations

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.736× | 0.642× | +14.73% | +7.42% to +19.88% |
| Compiled entry | 1.021× | 0.873× | +17.02% | +11.30% to +19.98% |

Original and decoded traces identify the ordered reduction at source sites 2–4 and its borrowed transpose successor at site 5. The reduction can own each operation that it replaces. The transpose is already emitted and stays in the control flow. The trace compiler emitted Objects byte-identical to the baseline.

The fused reduction removes the 224-byte sum vector and the 224-byte mean vector. Payload requests fall from five to three and requested payload falls from 20,160 to 19,712 bytes. The reached divide count remains 406 two-lane divisions. The centered matrix and Gram storage are preserved.

The 418 independent input and storage checks cover rectangular and empty matrices, NaN payloads, signed zero, bounded denial, an escaping coefficient, distinct matrices, and a terminal transpose. The other 29 suite programs have byte-identical original and decoded Objects and linked workers.

[Independent confirmation](../component-covariance-centering-continuation-recheck/README.md)
