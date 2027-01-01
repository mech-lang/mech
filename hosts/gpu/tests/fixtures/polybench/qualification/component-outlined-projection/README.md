# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 3.952× | 4.290× | -7.87% | -11.49% to -3.35% |
| gramschmidt | screen | entry | 4.000× | 4.211× | -5.01% | -11.83% to +3.06% |
| gramschmidt | confirm | whole | 3.987× | 4.426× | -9.92% | -13.00% to -3.80% |
| gramschmidt | confirm | entry | 4.031× | 4.141× | -2.67% | -9.15% to +2.48% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the previous Gram–Schmidt compiler. The outlined variant removed repeated integer frame loads but both complete-call stages regressed with confidence intervals below zero. Both compiled-entry point estimates were also slower, with intervals spanning zero. Preserve the measured variant and diagnostics for subsequent work.
