# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.277× | 1.224× | +4.31% | -5.17% to +16.69% |
| durbin | screen | entry | 1.282× | 1.297× | -1.19% | -6.02% to +11.62% |
| durbin | confirm | whole | 1.300× | 1.238× | +5.04% | -7.91% to +17.92% |
| durbin | confirm | entry | 1.242× | 1.242× | +0.03% | -6.16% to +10.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the source-placed coefficient on the scalar schedule. The complete-call confirmations improved 5.04% and 9.05%. The pooled estimate is 7.03%, with both entry results and the pooled confidence interval reported. The SIMD candidates remain comparative evidence.

## Reached work and recovery

The compiler keeps the source coefficient at its original dividing instruction and reuses that value across the active reflected pairs, the center and the endpoint. The reached 39-pivot execution now performs 39 coefficient divisions, down from 439. Output bits, 819 charged cell stores, heap counters and checked replay match the accepted compiler. The change uses the existing Cranelift definition-placement proof for the capture of a source division.

The two independent complete-call confirmations favor the scalar update schedule with the shared coefficient. Their pooled estimate is 1.299× → 1.213× C, +7.03%, with a 95% interval from −0.30% to +14.02%. The separate compiled-entry estimate is 1.224× → 1.256× C, −2.51%, with an interval from −7.07% to +4.65%. [Independent recheck](../component-scalar-reflected-division-recheck/README.md)
