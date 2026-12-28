# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| bicg | screen | whole | 1.063× | 1.063× | +0.00% | -11.76% to +11.95% |
| bicg | screen | entry | 1.049× | 0.964× | +8.87% | +0.00% to +39.42% |
| bicg | confirm | whole | 1.000× | 0.878× | +13.92% | +2.16% to +28.53% |
| bicg | confirm | entry | 0.949× | 0.833× | +13.84% | +6.22% to +24.15% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Pooled confirmations

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.983× | 0.889× | +10.63% | +1.45% to +18.79% |
| Compiled entry | 1.058× | 0.900× | +17.58% | +12.10% to +24.72% |

The rule shares one aligned allocation for both terminal F64 results in the proved shared matrix-vector plan. Its two independent owners use the existing inline registry path when the heap starts empty. The rule applies with or without bias additions. BiCG goes from four physical allocations and releases to one each. Both arms charge two logical requests and 640 payload bytes.

The original and decoded results, exceptions, source origins and logical storage counters matched the baseline in 2,888 changed-input calls. The independent plain-product example changes operand names and swaps output order. The other 29 programs retain byte-identical Objects and linked workers. [Independent confirmation](../component-paired-terminal-results-recheck/README.md)
