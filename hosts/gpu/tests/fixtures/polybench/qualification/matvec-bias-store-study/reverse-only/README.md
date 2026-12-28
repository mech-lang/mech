# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.105× | 2.344× | -10.20% | -14.81% to +3.94% |
| mvt | screen | entry | 1.435× | 1.377× | +4.22% | -10.08% to +15.57% |
| mvt | confirm | whole | 1.984× | 2.129× | -6.80% | -15.93% to +10.37% |
| mvt | confirm | entry | 1.475× | 1.508× | -2.19% | -15.99% to +8.12% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The reverse-only transformation removed 40 result loads and 40 stores with the same 40 SIMD bias-add instructions. Complete-call confirmation reached 2.129× from 1.984× (−6.80%). Compiled-entry confirmation reached 1.508× from 1.475× (−2.19%). The paired intervals span zero and the two complete-call probes favor the register seed. The accepted compiler is the register-seeded revision.
