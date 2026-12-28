# Emit the selected triangle of a Gram epilogue

A source-proved row selection can consume a private symmetric right product and its pointwise epilogue. The compiler verifies the complete source span, both one-based range extents, any declared row constraint and the current shapes. The selected dots keep their original operand and summation order. Each finished lower span is written directly into the result, followed by the original upper span. Alternate shapes and bounded allocation use the checked source route.

SYRK evaluates the same 465 selected dots. It removes 435 reflected Gram stores and reduces pointwise cell evaluations from 2,700 to 1,395. Payload requests fall from two to one, and peak payload falls from 14,400 to 7,200 bytes. The entry grows from 12,620 to 13,956 code bytes and from 1,248 to 1,264 stack bytes. The outlined numerical function spans 2,304 bytes before the entry in the recorded Object. [Executed work](executed-work.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| SYRK, focused | Complete call | 0.969× | 0.833× | +16.35% |
| SYRK, full suite | Complete call | 1.008× | 0.789× | +27.69% |
| SYRK, confirmation | Complete call | 1.008× | 0.850× | +18.52% |
| Optimization geometric mean | Complete call | 1.676× | 1.651× | +1.53% |
| SYRK, focused | Compiled entry | 0.894× | 0.559× | +59.86% |
| SYRK, full suite | Compiled entry | 0.883× | 0.681× | +29.74% |
| SYRK, confirmation | Compiled entry | 0.835× | 0.709× | +17.79% |
| Optimization geometric mean | Compiled entry | 1.672× | 1.629× | +2.63% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 5/15 | 4/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

The initial inline trial improved complete calls and showed bimodal one-shot compiled entries in two fresh comparisons. The final build isolates the numerical loop in a local Cranelift function and preserves declared collection-row constraints. SYRK improved on both clocks in all three matched campaigns and is the only changed Object. Both full-set speedup intervals exclude zero. Each timing stage uses 24 balanced observations per program per arm. [Inline trial](inline-trial-evidence.json) · [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All 30 programs pass strict C qualification in original and decoded form and match the preceding compiler's recorded bits. Linked SYRK checks cover odd extents, alternate range endpoints, empty reductions, aliased inputs, signed zeros, cancellation, distinct NaN payloads and bounded allocation. A separate fixed-row witness selects the strict lower triangle and copies the complement from a distinct source. [Program qualification](qualification.json) · [SYRK edge checks](phase-edges.json) · [Fixed-row witness](fixed-row-witness.json)
