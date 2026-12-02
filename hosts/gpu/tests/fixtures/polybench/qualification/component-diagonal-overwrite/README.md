# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 2.384× | 1.470× | +62.16% | +53.97% to +68.08% |
| correlation | screen | entry | 2.855× | 1.592× | +79.37% | +69.55% to +85.17% |
| correlation | confirm | whole | 2.307× | 1.500× | +53.78% | +44.54% to +66.07% |
| correlation | confirm | entry | 2.805× | 1.562× | +79.57% | +69.09% to +91.16% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the diagonal overwrite. Correlation improved at the complete-call and compiled-entry boundaries in both independent comparisons. The final Objects removed 35 of 46 private payload requests and all heap-growth copying while producing matching result words across both source forms and negative witnesses.
