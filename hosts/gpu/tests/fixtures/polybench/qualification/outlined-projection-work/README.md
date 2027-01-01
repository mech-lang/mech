# Outlined ordered projection pivot

The ordinary compact Gram–Schmidt entry calls a local function for the admitted ordered projection and its transactional rollback. Input validation, heap ownership, output publication and ordinary source replay remain in the caller. Original and decoded entries matched the same 2,100 matrix cells. Success, late nonfinite replay, retry, aliases, changed geometries, expired cutoffs and bounded allocation refusals matched the previous compiler's outputs and storage counters.

| Executed instructions on the fixed input | Previous | Outlined |
|---|---:|---:|
| Integer frame loads in the paired dot and residual blocks | 8,820 | 0 |
| Vector frame loads in the same blocks | 2,156 | 2,156 |
| Instructions in those two blocks | 78,008 | 68,796 |
| Total frame loads, public entry plus local pivot | 23,975 | 14,417 |
| Total frame stores, public entry plus local pivot | 6,524 | 6,667 |

Real native counters reached both paired blocks 196 times. Every previous integer frame load in those blocks used one slot holding the A base pointer. Separately, the outlined function accounted for 29 integer and 2,426 vector frame loads per call, plus 29 integer and 424 vector frame stores. Frames include prologue, locals and spills addressed literally from SP or FP. Loads and stores through another register are outside this classification.

The score-pinned strict C control calls its compiled Gram–Schmidt kernel. Its two-column loop has 173 instructions, including 46 loads and 25 stores. All 71 address memory through ordinary registers. The compact entry still enforces nonfinite checks, original input/output semantics and exact arithmetic rollback. It preserved four payload allocations, 17,056 B of cumulative requests, 29 admitted pivots and 64,960 B of recovery journal writes on the fixed MINI input.

Run `python3 verify.py` to check the source/worker hashes, recorded calls, counter probe results and before/after attribution. Run `python3 verify.py --replay` on Apple Silicon macOS to rerun the archive’s linked workers. The archive contains both forms, checked diagnostic and ordinary Objects, workload inputs, generated executable counters and exact observed outputs. Physical instruction counts measure work. The independent paired timing study reports the effect on wall time.
