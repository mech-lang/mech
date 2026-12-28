# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gemm | screen | whole | 0.865× | 0.715× | +20.95% | +14.30% to +26.06% |
| gemm | screen | entry | 0.985× | 0.637× | +54.62% | +47.73% to +68.23% |
| gemm | confirm | whole | 0.830× | 0.695× | +19.41% | +15.70% to +27.85% |
| gemm | confirm | entry | 0.995× | 0.634× | +56.99% | +45.38% to +67.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
