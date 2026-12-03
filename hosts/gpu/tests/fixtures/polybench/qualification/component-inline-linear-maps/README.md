# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 4.272× | 4.861× | -12.11% | -17.62% to -3.76% |
| deriche | screen | whole | 2.283× | 2.265× | +0.81% | -0.77% to +1.32% |
| durbin | screen | whole | 1.540× | 1.475× | +4.38% | -0.02% to +8.94% |
| correlation | screen | whole | 1.432× | 1.416× | +1.14% | -5.28% to +8.72% |
| gramschmidt | screen | entry | 4.239× | 4.608× | -8.01% | -14.28% to -1.03% |
| deriche | screen | entry | 2.312× | 2.304× | +0.33% | -1.97% to +1.12% |
| durbin | screen | entry | 1.735× | 1.688× | +2.80% | -3.68% to +14.02% |
| correlation | screen | entry | 1.479× | 1.475× | +0.31% | -4.90% to +4.56% |
| gramschmidt | confirm | whole | 4.092× | 4.501× | -9.09% | -16.78% to -3.38% |
| deriche | confirm | whole | 2.262× | 2.265× | -0.15% | -1.04% to +0.57% |
| durbin | confirm | whole | 1.526× | 1.499× | +1.75% | -3.49% to +11.37% |
| correlation | confirm | whole | 1.327× | 1.355× | -2.11% | -6.89% to +3.09% |
| gramschmidt | confirm | entry | 3.955× | 4.564× | -13.35% | -17.51% to -0.27% |
| deriche | confirm | entry | 2.290× | 2.321× | -1.30% | -2.67% to -0.12% |
| durbin | confirm | entry | 1.741× | 1.661× | +4.85% | +1.92% to +13.52% |
| correlation | confirm | entry | 1.424× | 1.424× | +0.00% | -5.11% to +6.75% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the inline experiment for comparison. Gram–Schmidt complete calls moved from 4.092× to 4.501× strict C in confirmation, even with 16 fewer requested payload bytes. Its compiled entry went from 3.955× to 4.564×. The generated entry grew by 16,088 code bytes and 4,000 stack bytes. The next experiment outlines the same map body. There were zero holdout timings.
