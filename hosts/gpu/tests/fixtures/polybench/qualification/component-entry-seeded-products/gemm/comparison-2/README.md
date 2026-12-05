# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gemm | screen | whole | 0.813× | 0.670× | +21.30% | +14.26% to +26.12% |
| gemm | screen | entry | 0.957× | 0.590× | +62.12% | +48.83% to +74.22% |
| gemm | confirm | whole | 0.784× | 0.676× | +15.99% | +10.42% to +27.55% |
| gemm | confirm | entry | 0.941× | 0.621× | +51.58% | +43.07% to +60.46% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
