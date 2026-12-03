# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.155× | 1.135× | +1.75% | -4.71% to +10.14% |
| correlation | screen | entry | 1.311× | 1.254× | +4.58% | -1.91% to +14.63% |
| correlation | confirm | whole | 1.088× | 1.017× | +7.01% | +0.40% to +14.51% |
| correlation | confirm | entry | 1.173× | 1.113× | +5.31% | -3.32% to +10.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The Correlation complete-call confirmation supports a 7.01% gain. The full-suite Correlation point estimates improve at both boundaries. The five prior winning actors match byte for byte, and source tracing confirms the two intermediate allocations and their stores are absent.

## Reached work

Correlation stores each final coefficient directly after applying the original selection and scalar operation to its ordered reduction result. The deviations and guarded rows account for two eliminated allocations, 448 requested bytes and 56 intermediate stores. The call uses three payload requests and 13,664 requested bytes. Peak payload is 13,440 bytes.

The exact C live-outs qualify in source and decoded form. The linked witnesses cover both reduction axes, each scalar operand order, nonfinite words, signed zeros, empty shapes and caller storage denial. The comparison walks both outcomes and declines escaping intermediates and unproved arithmetic inside an arm. The five prior optimization winners have identical linked workers at both timing boundaries.
