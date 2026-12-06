# Pair loads from shifted row origins

A finite rectangular row can share one adjusted address for successive paired loads when the source column is offset from the pair instruction’s scaled displacement. The compiler budgets at most two additional live addresses for this schedule. The target still needs at least two distinct streams of adjacent input packs.

On FDTD 2D the second electric sweep and the magnetic sweep issue 13,860 fewer load and store instructions per call. The electric row adds two address instructions and the magnetic row adds one. The net reduction is 12,680 loop instructions per call. Each row reads and writes the same bytes and preserves the ordered floating operations. The numerical phase goes from 4,784 to 4,656 code bytes, with a 176-byte frame. [Executed work](executed-work.json) · [Previous phase](previous-phase.s.txt) · [Current phase](current-phase.s.txt)

| FDTD 2D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.149× | 1.114× | +3.09% |
| Focused | Compiled entry | 1.109× | 1.094× | +1.31% |
| Confirmation | Complete call | 1.137× | 1.117× | +1.79% |
| Confirmation | Compiled entry | 1.121× | 1.112× | +0.78% |
| Second confirmation | Complete call | 1.138× | 1.117× | +1.83% |
| Second confirmation | Compiled entry | 1.137× | 1.125× | +1.08% |
| First full run | Complete call | 1.156× | 1.141× | +1.29% |
| First full run | Compiled entry | 1.148× | 1.139× | +0.80% |
| Full repeat | Complete call | 1.164× | 1.142× | +1.85% |
| Full repeat | Compiled entry | 1.106× | 1.112× | -0.52% |
| Pooled | Complete call | 1.148× | 1.126× | +1.97% |
| Pooled | Compiled entry | 1.124× | 1.116× | +0.69% |

The pooled ratios give equal weight to five fresh matches. The 95% matched-triple speedup intervals are +0.25% to +3.48% for complete calls and -0.68% to +2.46% for compiled entry. [Pooled timing](pooled-fdtd.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.012× | 0.958× | 10/15 | 8/15 | 8/15 |
| Optimization, full repeat | 0.997× | 0.947× | 10/15 | 9/15 | 9/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

The broader shifted schedule grew Jacobi 2D’s frame from 112 to 128 bytes and slowed its complete calls. The address budget restores its previous Object and timing workers byte for byte. FDTD 2D is the sole changed Object in the final comparison. Trisolv measured above 1× on compiled entry in the latest repeat with the same worker as the previous compiler. [Selection trial](selection-trial.json) · [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.317× | 1.451× |
| adi | 1.429× | 1.410× |
| gemver | 1.345× | 1.154× |
| jacobi-2d | 1.238× | 1.104× |
| fdtd-2d | 1.142× | 1.112× |
| symm | 0.988× | 0.928× |
| floyd-warshall | 0.948× | 0.948× |
| heat-3d | 0.917× | 0.879× |
| ludcmp | 0.884× | 0.979× |
| syr2k | 0.868× | 0.836× |
| trisolv | 0.842× | 1.144× |
| syrk | 0.825× | 0.525× |
| trmm | 0.742× | 0.646× |
| lu | 0.719× | 0.674× |
| gesummv | 0.623× | 0.920× |

All 30 programs pass strict C qualification and reproduce the previous output bits in original and decoded form. Independent linked rows cover odd and even widths, packed and scalar tails, in-place same-cell reads, zero steps, nonfinite values, geometry changes, aliasing, and bounded allocation refusal. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate rows](alternate-row-edges.json)
