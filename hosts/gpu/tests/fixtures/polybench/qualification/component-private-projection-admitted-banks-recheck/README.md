# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.940× | 1.777× | +9.16% | +0.32% to +16.66% |
| gramschmidt | screen | entry | 1.939× | 1.624× | +19.40% | +11.62% to +30.89% |
| gramschmidt | confirm | whole | 2.115× | 1.951× | +8.39% | +0.91% to +22.54% |
| gramschmidt | confirm | entry | 2.043× | 1.590× | +28.51% | +21.46% to +31.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent confirmation using the same validated actors.
