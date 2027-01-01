# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.925× | 0.636× | +45.43% | +20.79% to +61.62% |
| atax | screen | entry | 1.135× | 0.892× | +27.27% | +0.00% to +58.54% |
| atax | confirm | whole | 0.898× | 0.666× | +34.67% | +19.33% to +52.14% |
| atax | confirm | entry | 1.016× | 0.833× | +21.93% | +11.59% to +27.05% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
