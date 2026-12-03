# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 1.676× | 0.988× | +69.64% | +65.65% to +72.58% |
| deriche | screen | entry | 1.697× | 0.979× | +73.24% | +70.40% to +75.15% |
| deriche | confirm | whole | 1.683× | 0.982× | +71.33% | +67.53% to +75.75% |
| deriche | confirm | entry | 1.676× | 0.975× | +71.89% | +68.49% to +74.89% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained after separate screening and confirmation put the paired Deriche complete call and compiled entry below strict C. The packed recurrence preserves per-line arithmetic, qualified words, and failure handling.

## Reached work and recovery

The two private generators still complete once per call. The paired machine code executes 8,192 recurrence steps with two F64 lanes, preserving the 16,384 original per-line steps and their arithmetic order. The previous scalar machine code executed each step independently. Heap requests and physical heap work agree. The same native frame verifies logical traversal counts with the paired emitter and the scalar emitter.

Linked original and decoded checks cover odd and even rectangular lines, source-dependent floating-point branches, partial and read-before-write seed use, signed zeros, nonfinite values, changed inputs, and bounded-resource recovery.
