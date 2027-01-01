# Inline the initial copies into small private matrix banks

A fixed bank of at most 32 binary64 elements can be copied through SIMD registers on AArch64. The emitted caller loads each seed before storing its snapshot and records the existing copy event. Odd lengths use a final raw word. Projection-specific seed handling and larger banks use their established paths.

The admitted Jacobi 1D caller replaces two 240-byte memmove calls with 30 vector loads and 30 vector stores. The numerical phase disassembles identically. Caller code grows from 5,872 to 6,040 bytes and its frame drops from 880 to 864 bytes. [Work census](executed-work.json) · [Previous caller](previous-caller.s.txt) · [Current caller](current-caller.s.txt)

| Jacobi 1D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 2.374× | 2.417× | -1.78% |
| Focused | Compiled entry | 2.051× | 1.717× | +19.47% |
| Confirmation | Complete call | 2.416× | 1.834× | +31.73% |
| Confirmation | Compiled entry | 1.668× | 1.626× | +2.58% |
| First full run | Complete call | 2.618× | 2.239× | +16.95% |
| First full run | Compiled entry | 1.543× | 1.678× | -8.05% |
| Full repeat | Complete call | 2.502× | 2.000× | +25.11% |
| Full repeat | Compiled entry | 1.600× | 1.600× | +0.00% |
| Pooled | Complete call | 2.476× | 2.111× | +17.30% |
| Pooled | Compiled entry | 1.705× | 1.655× | +3.03% |

The pooled estimate equally weights each comparison's ratio of medians. A matched-triple bootstrap gives a complete-call speedup interval of +10.82% to +27.03% and a compiled-entry interval of −3.94% to +14.85%. [Pooled results](pooled-jacobi.json)

| Suite | Complete-call geometric mean | Compiled-entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.017× | 0.984× | 10/15 | 8/15 | 8/15 |
| Optimization, full repeat | 1.030× | 0.979× | 10/15 | 8/15 | 8/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

Jacobi 1D is the only changed Object. All 30 programs passed strict C qualification and matched the previous output bits in original and decoded form. Linked runs match output bits and heap behavior across four heaps, including allocation denial, aliases, nonfinite inputs and odd bank lengths. The Jacobi 1D call still owns one 240-byte result. [Matched results](scores.json) · [Qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate seed checks](alternate-seeds.json)
