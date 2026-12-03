# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.310× | 1.223× | +7.09% | -3.68% to +15.00% |
| correlation | screen | entry | 1.261× | 1.261× | -0.01% | -4.16% to +6.25% |
| correlation | confirm | whole | 1.187× | 1.242× | -4.44% | -8.32% to +4.29% |
| correlation | confirm | entry | 1.284× | 1.235× | +3.96% | -0.76% to +8.54% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The source-site trace confirms a 7,168-byte allocation removed. The isolated complete-call and compiled-entry confirmations have opposite point estimates with intervals spanning zero. The next study evaluates the storage reuse together with the upstream coefficient fusion.
