# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 3.262× | 1.559× | +109.29% | +102.18% to +116.67% |
| cholesky | screen | entry | 2.955× | 1.437× | +105.63% | +100.00% to +112.38% |
| cholesky | confirm | whole | 3.248× | 1.594× | +103.73% | +100.00% to +109.73% |
| cholesky | confirm | entry | 2.917× | 1.407× | +107.30% | +94.63% to +115.27% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Screen and confirmation improved both boundaries. Across 10,660 ordered terms, the selected loop executes 5,130 paired multiplies and 400 scalar tail multiplies.
