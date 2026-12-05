# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.908× | 0.761× | +19.37% | +13.63% to +26.17% |
| 3mm | screen | entry | 2.043× | 0.966× | +111.47% | +51.31% to +174.15% |
| 3mm | confirm | whole | 0.878× | 0.735× | +19.56% | +13.37% to +30.64% |
| 3mm | confirm | entry | 2.231× | 0.975× | +128.78% | +72.87% to +164.44% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
