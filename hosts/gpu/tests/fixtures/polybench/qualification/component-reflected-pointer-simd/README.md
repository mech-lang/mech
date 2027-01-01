# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.225× | 1.250× | -1.97% | -12.27% to +5.09% |
| durbin | screen | entry | 1.266× | 1.235× | +2.52% | -3.70% to +14.69% |
| durbin | confirm | whole | 1.211× | 1.184× | +2.21% | -3.19% to +9.29% |
| durbin | confirm | entry | 1.297× | 1.251× | +3.72% | -4.92% to +11.54% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the paired in-place reflected update with its separately confirmed 7.87% compiled-entry gain and exact edge-case outputs.

Both emitted forms execute 180 four-cell vector groups and 20 scalar pairs, replacing 380 scalar pairs. Mech makes the same 39 coefficient divisions and 380 ordered dot pairs. The reflected pair loops execute 5,778 → 2,898 ARM64 instructions, excluding setup, center, endpoint and publication. The matched Durbin entry improved from 1.297× to 1.203× C (+7.87%, 95% interval +0.67% to +12.55%). Complete calls moved 1.175× → 1.187× C (−1.07%, interval −5.25% to +3.42%). The exact output and allocator status match for 294 edge-case calls.
