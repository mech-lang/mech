# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.273× | 1.176× | +8.23% | +4.11% to +11.60% |
| gramschmidt | screen | entry | 1.135× | 1.092× | +3.94% | -0.55% to +7.95% |
| gramschmidt | confirm | whole | 1.271× | 1.199× | +6.04% | -1.91% to +10.20% |
| gramschmidt | confirm | entry | 1.103× | 1.109× | -0.55% | -5.26% to +4.97% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
