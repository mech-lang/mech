# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.052× | 1.191× | -11.65% | -23.65% to +1.10% |
| 3mm | screen | entry | 1.280× | 2.696× | -52.52% | -54.33% to -48.37% |
| 3mm | confirm | whole | 1.065× | 1.179× | -9.60% | -20.37% to +1.48% |
| 3mm | confirm | entry | 1.224× | 2.707× | -54.77% | -57.05% to -53.09% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
