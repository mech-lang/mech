# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.203× | 1.250× | -3.72% | -10.44% to +5.04% |
| bicg | screen | whole | 0.815× | 0.685× | +18.93% | +1.37% to +35.66% |
| mvt | screen | entry | 0.811× | 0.852× | -4.76% | -16.67% to +3.32% |
| bicg | screen | entry | 0.588× | 0.638× | -7.81% | -22.22% to +9.32% |
| mvt | confirm | whole | 1.188× | 1.125× | +5.53% | -1.39% to +18.38% |
| bicg | confirm | whole | 0.721× | 0.640× | +12.70% | +3.07% to +22.31% |
| mvt | confirm | entry | 0.831× | 0.893× | -6.95% | -11.64% to +1.87% |
| bicg | confirm | entry | 0.573× | 0.613× | -6.52% | -12.50% to +2.24% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
