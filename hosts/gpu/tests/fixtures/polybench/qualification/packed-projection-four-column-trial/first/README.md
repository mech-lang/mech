# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.631× | 1.643× | -0.72% | -8.70% to +8.34% |
| gramschmidt | screen | entry | 1.453× | 1.417× | +2.49% | -3.17% to +8.09% |
| gramschmidt | confirm | whole | 1.506× | 1.506× | +0.01% | -4.80% to +5.93% |
| gramschmidt | confirm | entry | 1.350× | 1.332× | +1.36% | -2.19% to +6.49% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
