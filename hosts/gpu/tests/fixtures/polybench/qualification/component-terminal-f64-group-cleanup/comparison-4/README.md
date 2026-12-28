# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.194× | 1.109× | +7.66% | -1.07% to +19.06% |
| gramschmidt | screen | entry | 1.060× | 1.066× | -0.57% | -5.07% to +4.70% |
| gramschmidt | confirm | whole | 1.135× | 1.129× | +0.55% | -3.69% to +7.52% |
| gramschmidt | confirm | entry | 1.037× | 1.037× | +0.00% | -5.61% to +4.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
