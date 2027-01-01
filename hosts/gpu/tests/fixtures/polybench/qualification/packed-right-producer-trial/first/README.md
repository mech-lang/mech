# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.226× | 1.130× | +8.50% | -15.89% to +34.05% |
| 3mm | screen | entry | 1.254× | 1.286× | -2.49% | -13.33% to +9.02% |
| 3mm | confirm | whole | 1.204× | 1.198× | +0.50% | -21.14% to +19.40% |
| 3mm | confirm | entry | 1.143× | 1.158× | -1.29% | -22.52% to +11.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
