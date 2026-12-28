# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 3.319× | 2.361× | +40.60% | +30.14% to +47.14% |
| gramschmidt | screen | entry | 2.473× | 2.551× | -3.08% | -9.09% to +0.49% |
| gramschmidt | confirm | whole | 2.970× | 2.410× | +23.24% | +14.48% to +32.95% |
| gramschmidt | confirm | entry | 2.472× | 2.478× | -0.24% | -7.11% to +8.07% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the matched complete-call improvement of 28.61%. The prepared entry comparison is inconclusive. Counting confirmed that the private-bank scan replaces 4,500 repeated result exponent checks with 300 packed checks and preserves all 8,700 ordered residual stores. A directed overflow reaches the scan, skips publication, and replays from the original inputs.

A counted terminal-only overflow entered the first vector check and skipped the handoff. All scoped correctness checks passed for both emitted forms.
