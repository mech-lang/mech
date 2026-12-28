# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 3.147× | 2.953× | +6.56% | -0.58% to +12.20% |
| gramschmidt | screen | entry | 2.958× | 2.443× | +21.08% | +14.16% to +25.20% |
| gramschmidt | confirm | whole | 3.178× | 2.994× | +6.16% | -10.09% to +10.32% |
| gramschmidt | confirm | entry | 3.105× | 2.500× | +24.19% | +16.03% to +33.16% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the matched compiled-entry improvement on the optimization set. Two independent confirmations show the Gram–Schmidt entry gain, the complete-call effect remains inconclusive, and all eight previous optimization winners match byte for byte. Qualification and the counted work establish narrower private copies under the same source semantics.
