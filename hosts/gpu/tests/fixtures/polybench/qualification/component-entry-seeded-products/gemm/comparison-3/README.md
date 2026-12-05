# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gemm | screen | whole | 0.837× | 0.702× | +19.17% | +12.91% to +30.31% |
| gemm | screen | entry | 1.120× | 0.630× | +77.77% | +59.38% to +85.45% |
| gemm | confirm | whole | 0.808× | 0.675× | +19.72% | +10.55% to +27.27% |
| gemm | confirm | entry | 1.000× | 0.637× | +56.94% | +43.50% to +76.23% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
