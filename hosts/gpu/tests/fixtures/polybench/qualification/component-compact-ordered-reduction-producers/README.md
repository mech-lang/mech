# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.500× | 1.345× | +11.50% | +3.56% to +21.69% |
| correlation | screen | entry | 1.546× | 1.386× | +11.48% | +2.39% to +23.26% |
| correlation | confirm | whole | 1.410× | 1.255× | +12.33% | +4.23% to +17.37% |
| correlation | confirm | entry | 1.432× | 1.257× | +13.89% | +10.52% to +19.68% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Correlation was the only changed optimization executable. Fresh confirmation improved the complete call by 12.33 percent and compiled entry by 13.89 percent. The selected source closure eliminated three intermediate payload requests and 7616 requested bytes. Both source forms, exact output and error checks, bounded replay, and the 119 focused tests passed.
