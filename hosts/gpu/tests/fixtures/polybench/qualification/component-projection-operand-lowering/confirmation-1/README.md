# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.337× | 1.259× | +6.22% | -2.24% to +15.08% |
| gramschmidt | screen | entry | 1.239× | 1.151× | +7.58% | +0.49% to +14.79% |
| gramschmidt | confirm | whole | 1.262× | 1.244× | +1.42% | -3.29% to +8.74% |
| gramschmidt | confirm | entry | 1.202× | 1.083× | +10.97% | +2.69% to +17.56% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
