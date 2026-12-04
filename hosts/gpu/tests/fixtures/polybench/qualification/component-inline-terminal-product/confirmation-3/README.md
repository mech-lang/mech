# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.867× | 0.674× | +28.64% | +18.27% to +48.13% |
| atax | screen | entry | 1.000× | 0.746× | +34.08% | +21.64% to +41.51% |
| atax | confirm | whole | 0.870× | 0.706× | +23.12% | +12.78% to +36.69% |
| atax | confirm | entry | 1.015× | 0.830× | +22.22% | +11.11% to +37.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
