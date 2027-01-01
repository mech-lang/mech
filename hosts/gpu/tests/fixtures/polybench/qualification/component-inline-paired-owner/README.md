# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.873× | 1.528× | +22.59% | +10.46% to +28.38% |
| mvt | screen | entry | 1.197× | 1.148× | +4.29% | -7.13% to +13.04% |
| mvt | confirm | whole | 1.771× | 1.508× | +17.45% | +9.55% to +36.21% |
| mvt | confirm | entry | 1.182× | 1.108× | +6.61% | +0.00% to +17.92% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

The physical allocation and release counts drop from two to one, with two live views retaining their usual ownership. This comparison uses the final linked workers. The unchanged 29 ordinary linked workers match release at both primary boundaries. The paired-runtime change is confined to Objects that import the paired allocator.
