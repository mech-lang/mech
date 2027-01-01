# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 0.911× | 0.916× | -0.48% | -6.41% to +3.44% |
| covariance | screen | whole | 0.751× | 0.735× | +2.20% | -3.40% to +6.91% |
| covariance | screen | entry | 1.029× | 1.028× | +0.01% | -5.32% to +5.56% |
| correlation | screen | entry | 0.898× | 0.888× | +1.10% | -8.50% to +7.21% |
| correlation | confirm | whole | 0.900× | 0.901× | -0.01% | -3.75% to +6.58% |
| covariance | confirm | whole | 0.778× | 0.735× | +5.77% | -0.88% to +10.60% |
| covariance | confirm | entry | 0.995× | 0.991× | +0.48% | -5.56% to +4.39% |
| correlation | confirm | entry | 0.912× | 0.878× | +3.89% | -1.12% to +7.79% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
