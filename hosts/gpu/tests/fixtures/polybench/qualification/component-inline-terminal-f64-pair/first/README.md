# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.558× | 1.279× | +21.85% | +8.47% to +33.32% |
| bicg | screen | whole | 0.860× | 0.760× | +13.17% | +5.94% to +19.47% |
| mvt | screen | entry | 1.091× | 1.121× | -2.66% | -11.89% to +5.60% |
| bicg | screen | entry | 0.885× | 0.731× | +21.05% | +10.00% to +34.61% |
| mvt | confirm | whole | 1.563× | 1.328× | +17.68% | +7.06% to +28.04% |
| bicg | confirm | whole | 0.848× | 0.737× | +15.09% | +6.84% to +20.10% |
| mvt | confirm | entry | 1.266× | 1.234× | +2.55% | -5.14% to +9.70% |
| bicg | confirm | entry | 0.947× | 0.829× | +14.29% | +0.00% to +28.08% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
