# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gemm | screen | whole | 0.810× | 0.690× | +17.41% | +6.92% to +25.01% |
| gemm | screen | entry | 0.961× | 0.586× | +63.88% | +50.83% to +72.90% |
| gemm | confirm | whole | 0.762× | 0.676× | +12.66% | +5.24% to +23.54% |
| gemm | confirm | entry | 0.970× | 0.616× | +57.40% | +49.62% to +68.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
