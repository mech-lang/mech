# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.852× | 1.555× | +19.06% | +8.27% to +27.40% |
| mvt | screen | entry | 1.161× | 1.048× | +10.78% | +0.03% to +18.06% |
| mvt | confirm | whole | 1.814× | 1.661× | +9.24% | +0.02% to +26.73% |
| mvt | confirm | entry | 1.247× | 1.154× | +8.03% | -3.78% to +18.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

The physical allocation and release counts drop from two to one, with two live views retaining their usual ownership. This comparison uses the final linked workers. The unchanged 29 ordinary linked workers match release at both primary boundaries. The paired-runtime change is confined to Objects that import the paired allocator.
