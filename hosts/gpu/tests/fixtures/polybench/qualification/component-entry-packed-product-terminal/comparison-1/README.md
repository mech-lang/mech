# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.869× | 0.729× | +19.32% | +9.19% to +32.07% |
| 3mm | screen | entry | 2.350× | 0.985× | +138.57% | +52.51% to +180.29% |
| 3mm | confirm | whole | 0.898× | 0.768× | +16.95% | +10.19% to +24.06% |
| 3mm | confirm | entry | 1.783× | 1.000× | +78.34% | +52.60% to +155.88% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
