# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 2.123× | 1.710× | +24.12% | +21.33% to +25.86% |
| deriche | screen | entry | 2.135× | 1.713× | +24.66% | +22.63% to +26.28% |
| deriche | confirm | whole | 2.086× | 1.645× | +26.81% | +24.85% to +28.56% |
| deriche | confirm | entry | 2.119× | 1.694× | +25.06% | +24.03% to +27.02% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained after a repeated Deriche gain on both timing boundaries. The final compiler keeps the scored Objects and executables byte-identical to component B and adds an explicit guard-definition check.

## Reached work and recovery

Both Deriche generators still execute once per call. The source-derived proof removes four reached literal seed loops and 16,384 writes of eight bytes. The forward and reverse recurrences write every cell before any read. Logical traversal counts, payload allocation, and the original scalar arithmetic stay identical. The linked original and decoded checks cover both directions, rectangular sizes, partial writes, reads of a seed, nonfinite values, changed inputs, and bounded resource recovery.
