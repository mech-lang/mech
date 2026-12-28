# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.273× | 1.273× | -0.01% | -7.52% to +6.66% |
| gramschmidt | screen | entry | 1.110× | 1.147× | -3.19% | -6.25% to +2.15% |
| gramschmidt | confirm | whole | 1.273× | 1.249× | +1.95% | -3.67% to +8.18% |
| gramschmidt | confirm | entry | 1.133× | 1.169× | -3.08% | -7.64% to +1.56% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
