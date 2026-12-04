# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.278× | 1.249× | +2.37% | -4.69% to +10.57% |
| gramschmidt | screen | entry | 1.156× | 1.162× | -0.54% | -4.21% to +6.13% |
| gramschmidt | confirm | whole | 1.208× | 1.226× | -1.48% | -7.56% to +4.40% |
| gramschmidt | confirm | entry | 1.115× | 1.133× | -1.58% | -3.16% to +5.85% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
