# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.047× | 1.076× | -2.70% | -5.37% to +4.46% |
| mvt | screen | whole | 1.072× | 0.965× | +11.06% | +0.00% to +17.20% |
| bicg | screen | whole | 0.579× | 0.542× | +6.67% | -5.98% to +19.09% |
| gramschmidt | screen | entry | 1.054× | 1.000× | +5.39% | +0.58% to +8.58% |
| mvt | screen | entry | 0.790× | 0.758× | +4.19% | -2.24% to +15.87% |
| bicg | screen | entry | 0.662× | 0.647× | +2.40% | -6.82% to +21.88% |
| mvt | confirm | whole | 1.000× | 1.018× | -1.70% | -13.54% to +7.03% |
| gramschmidt | confirm | whole | 1.052× | 0.994× | +5.79% | -1.12% to +12.77% |
| bicg | confirm | whole | 0.590× | 0.578× | +2.05% | -11.20% to +12.76% |
| gramschmidt | confirm | entry | 1.012× | 0.971× | +4.26% | -1.17% to +11.22% |
| mvt | confirm | entry | 0.903× | 0.790× | +14.26% | -3.98% to +21.69% |
| bicg | confirm | entry | 0.635× | 0.662× | -4.07% | -18.75% to +10.24% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
