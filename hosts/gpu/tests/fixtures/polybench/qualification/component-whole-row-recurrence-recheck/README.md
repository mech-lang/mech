# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 1.461× | 1.007× | +45.09% | +33.16% to +50.32% |
| cholesky | screen | entry | 1.399× | 0.990× | +41.31% | +36.79% to +49.84% |
| cholesky | confirm | whole | 1.513× | 1.013× | +49.34% | +43.95% to +56.16% |
| cholesky | confirm | entry | 1.354× | 0.954× | +42.02% | +38.78% to +45.44% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent replication of the complete-call and compiled-entry Cholesky gain.
