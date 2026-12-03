# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.773× | 1.757× | +0.87% | -4.16% to +8.16% |
| bicg | screen | whole | 1.162× | 1.010× | +15.05% | +0.97% to +28.85% |
| mvt | screen | entry | 1.400× | 1.315× | +6.49% | -1.10% to +25.00% |
| bicg | screen | entry | 1.053× | 1.066× | -1.24% | -12.23% to +17.71% |
| mvt | confirm | whole | 1.833× | 1.766× | +3.78% | -3.76% to +9.18% |
| bicg | confirm | whole | 1.218× | 0.999× | +21.91% | +12.76% to +31.05% |
| mvt | confirm | entry | 1.408× | 1.324× | +6.38% | -2.92% to +13.84% |
| bicg | confirm | entry | 1.052× | 1.065× | -1.23% | -11.93% to +5.01% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain proved six-row shared matrix-vector groups after the matched BiCG complete-call speedup and exact source and decoded qualification.

BiCG reaches 133 vector iterations with 3,192 ordered products and zero stack accesses in the reached loops. Three forward accumulators stay in registers across each group's complete column traversal. The reverse partial buffer receives each original term in order. The recorded MVT geometry stays in the previous full-column schedule. Source and decoded objects matched the previous exact outputs and allocation behavior, including signed zero, NaN payloads, odd geometry and allocation denial.
