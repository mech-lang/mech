# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 4.307× | 4.477× | -3.80% | -7.61% to -1.95% |
| deriche | screen | whole | 2.258× | 2.216× | +1.89% | +0.42% to +2.68% |
| durbin | screen | whole | 1.526× | 1.462× | +4.40% | -4.94% to +8.91% |
| correlation | screen | whole | 1.399× | 1.371× | +2.06% | -1.47% to +6.80% |
| gramschmidt | screen | entry | 4.224× | 3.925× | +7.61% | +0.28% to +12.63% |
| deriche | screen | entry | 2.281× | 2.285× | -0.18% | -1.06% to +1.94% |
| durbin | screen | entry | 1.687× | 1.531× | +10.21% | +2.99% to +17.21% |
| correlation | screen | entry | 1.429× | 1.500× | -4.71% | -9.04% to -0.33% |
| gramschmidt | confirm | whole | 4.092× | 4.258× | -3.91% | -11.80% to -1.08% |
| deriche | confirm | whole | 2.276× | 2.227× | +2.22% | +0.82% to +3.68% |
| durbin | confirm | whole | 1.526× | 1.500× | +1.75% | -2.59% to +10.44% |
| correlation | confirm | whole | 1.394× | 1.328× | +5.00% | +0.92% to +10.84% |
| gramschmidt | confirm | entry | 4.046× | 3.892× | +3.94% | -1.70% to +7.19% |
| deriche | confirm | entry | 2.313× | 2.287× | +1.13% | -0.06% to +2.21% |
| durbin | confirm | entry | 1.750× | 1.532× | +14.25% | +1.93% to +18.34% |
| correlation | confirm | entry | 1.467× | 1.453× | +0.98% | -5.73% to +4.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Outlining the shared scalar body recovered most of the Gram–Schmidt regression. The four-case compiled-entry confirmation improved 4.94 percent and complete calls improved 1.21 percent. Gram–Schmidt complete calls still slowed by 3.91 percent. The next candidate keeps the existing projection specialization in charge of its map sites. No holdout samples were taken.
