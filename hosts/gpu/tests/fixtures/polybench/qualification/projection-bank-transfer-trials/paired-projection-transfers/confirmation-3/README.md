# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.196× | 1.244× | -3.82% | -8.79% to +0.96% |
| gramschmidt | screen | entry | 1.133× | 1.145× | -1.04% | -6.30% to +4.40% |
| gramschmidt | confirm | whole | 1.217× | 1.236× | -1.50% | -6.64% to +4.52% |
| gramschmidt | confirm | entry | 1.139× | 1.127× | +1.08% | -1.07% to +5.44% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
