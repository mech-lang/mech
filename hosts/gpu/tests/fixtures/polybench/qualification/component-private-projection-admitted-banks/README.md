# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 2.134× | 1.921× | +11.12% | +2.71% to +22.01% |
| gramschmidt | screen | entry | 1.964× | 1.530× | +28.34% | +25.38% to +36.35% |
| gramschmidt | confirm | whole | 1.958× | 1.789× | +9.42% | -0.64% to +19.64% |
| gramschmidt | confirm | entry | 1.969× | 1.725× | +14.13% | +10.41% to +25.01% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the register-fed projection after confirmed gains on both boundaries.

The checked divisions supply both the selected output column and the ordered projection through registers. The source-normalization bank no longer carries an intermediate result. The exact linked workers count 600 fewer normalization copy loads and 65 fewer total vector stack transfers than standalone SIMD division. Exception and odd-height witnesses match exact source results, and the arithmetic copy witness stays on the separate path.
