# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.102× | 1.106× | -0.39% | -6.77% to +7.25% |
| correlation | screen | entry | 1.218× | 1.157× | +5.20% | -6.77% to +12.50% |
| correlation | confirm | whole | 1.069× | 1.021× | +4.66% | -0.40% to +10.73% |
| correlation | confirm | entry | 1.112× | 1.064× | +4.58% | -0.88% to +6.97% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained after reproducing the local complete-call gain on unchanged A/B actors. The pooled confirmed speedup is 5.97%, with a 95% interval of +0.02% to +9.75%. Prepared-entry uncertainty is reported. No holdout timing entered this decision.

## Reached work and recovery

The selected Gram producer now fills the dead second diagonal in each pair with the exact literal supplied by its sole consumer. In Correlation this removes 14 reached scalar dots, 448 multiplications and 448 ordered additions. Three scalar loop bodies disappear from the generated entry and the paired arithmetic sites are unchanged. The complete result bank is initialized and the dense nonfinite replay stays available. Native original and decoded checks compare odd and even shapes, empty axes, source bounds errors, nonfinite values, escaped diagonals, nonliteral fills and bounded resources.

The two fresh confirmation windows give a complete-call estimate of 1.108× → 1.045× C, +5.97%, with a 95% paired interval from +0.02% to +9.75%. The compiled-entry estimate is 1.137× → 1.095× C, +3.81%, with an interval from −0.67% to +6.67%. The pooled estimator weights the two confirmation windows equally and resamples complete triples within each window’s sampling epochs. The independent recheck includes the same actor identities and all process observations. [Recheck measurements](../component-dead-gram-diagonals-recheck/README.md)
