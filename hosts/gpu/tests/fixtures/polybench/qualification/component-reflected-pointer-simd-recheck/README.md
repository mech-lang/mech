# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.161× | 1.173× | -1.01% | -7.15% to +7.35% |
| durbin | screen | entry | 1.191× | 1.191× | +0.00% | -11.15% to +8.87% |
| durbin | confirm | whole | 1.140× | 1.190× | -4.24% | -9.96% to +2.34% |
| durbin | confirm | entry | 1.297× | 1.156× | +12.20% | +1.31% to +18.32% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent matched confirmation of the same Durbin Objects and prepared workers.
