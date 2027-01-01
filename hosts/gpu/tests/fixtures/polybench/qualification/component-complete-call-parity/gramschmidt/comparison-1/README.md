# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.030× | 0.982× | +4.81% | -1.87% to +9.87% |
| gramschmidt | screen | entry | 0.988× | 0.975× | +1.26% | -1.27% to +4.52% |
| gramschmidt | confirm | whole | 0.982× | 0.994× | -1.18% | -5.92% to +3.66% |
| gramschmidt | confirm | entry | 0.975× | 0.963× | +1.25% | -0.65% to +5.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
