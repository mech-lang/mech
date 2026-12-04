# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.440× | 1.320× | +9.12% | +2.14% to +15.60% |
| gramschmidt | screen | entry | 1.317× | 1.256× | +4.85% | +0.00% to +11.76% |
| gramschmidt | confirm | whole | 1.441× | 1.214× | +18.65% | +13.92% to +25.72% |
| gramschmidt | confirm | entry | 1.315× | 1.242× | +5.85% | +0.92% to +13.54% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
