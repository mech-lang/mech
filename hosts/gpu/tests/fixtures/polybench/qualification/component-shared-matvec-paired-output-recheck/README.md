# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.119× | 1.797× | +17.93% | +8.29% to +28.59% |
| bicg | screen | whole | 1.087× | 0.968× | +12.35% | +4.25% to +23.80% |
| mvt | screen | entry | 1.434× | 1.250× | +14.69% | +5.21% to +29.70% |
| bicg | screen | entry | 1.086× | 0.929× | +16.91% | +8.90% to +26.20% |
| mvt | confirm | whole | 2.074× | 1.685× | +23.05% | +14.25% to +32.53% |
| bicg | confirm | whole | 1.090× | 1.000× | +8.98% | +1.06% to +21.66% |
| mvt | confirm | entry | 1.323× | 1.088× | +21.60% | +5.45% to +28.84% |
| bicg | confirm | entry | 1.114× | 0.986× | +13.04% | +6.93% to +21.81% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The independent confirmation reproduces a BiCG entry ratio below C and a matched MVT improvement. The qualification and speeds are preserved as a component result.
