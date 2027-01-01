# Pair memory operations in finite rectangular rows

The compiler groups two adjacent SIMD packs in a proved finite row when at least two distinct contiguous input streams admit paired loads. The current-cell alias proof permits both reads before either private output store. The existing checked emitter handles guard failures and scalar tails.

On FDTD 2D the eligible electric and magnetic sweeps issue 23,940 fewer load and store instructions per call. They read and write the same bytes in each row and preserve the ordered floating operations. The numerical phase shrinks from 5,048 to 4,784 code bytes and from 192 to 176 stack bytes. [Executed work](executed-work.json) · [Previous phase](previous-phase.s.txt) · [Current phase](current-phase.s.txt)

| FDTD 2D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.153× | 1.136× | +1.51% |
| Focused | Compiled entry | 1.162× | 1.115× | +4.15% |
| Confirmation | Complete call | 1.160× | 1.154× | +0.48% |
| Confirmation | Compiled entry | 1.154× | 1.104× | +4.46% |
| Second confirmation | Complete call | 1.188× | 1.168× | +1.76% |
| Second confirmation | Compiled entry | 1.134× | 1.090× | +4.11% |
| First full run | Complete call | 1.164× | 1.142× | +1.86% |
| First full run | Compiled entry | 1.160× | 1.181× | -1.79% |
| Full repeat | Complete call | 1.169× | 1.148× | +1.84% |
| Full repeat | Compiled entry | 1.164× | 1.133× | +2.68% |
| Pooled | Complete call | 1.167× | 1.150× | +1.49% |
| Pooled | Compiled entry | 1.155× | 1.124× | +2.70% |

The pooled ratios give equal weight to five fresh matches. The 95% matched-triple speedup intervals are +0.02% to +2.89% for complete calls and +1.30% to +4.36% for compiled entry. [Pooled timing](pooled-fdtd.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.018× | 0.950× | 10/15 | 8/15 | 8/15 |
| Optimization, full repeat | 0.999× | 0.947× | 10/15 | 10/15 | 10/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

The broad schedule slowed Jacobi 2D complete calls in two matched runs. Its final Object and timing workers are byte-identical to the previous compiler. FDTD 2D is the sole changed Object in the final comparison. LUDCMP and Trisolv crossed 1× on compiled entry between the first full run and the repeat with identical executables. [Selection trial](selection-trial.json) · [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.098× | 1.601× |
| gemver | 1.427× | 1.139× |
| adi | 1.405× | 1.434× |
| jacobi-2d | 1.254× | 1.120× |
| fdtd-2d | 1.148× | 1.133× |
| floyd-warshall | 0.941× | 0.946× |
| heat-3d | 0.938× | 0.879× |
| syr2k | 0.936× | 0.844× |
| trisolv | 0.928× | 0.981× |
| ludcmp | 0.883× | 0.986× |
| trmm | 0.847× | 0.545× |
| syrk | 0.843× | 0.719× |
| symm | 0.734× | 0.876× |
| lu | 0.697× | 0.672× |
| gesummv | 0.661× | 0.849× |

All 30 programs pass strict C qualification and reproduce the previous output bits in original and decoded form. Independent linked rows cover odd and even widths, packed and scalar tails, in-place same-cell reads, zero steps, nonfinite values, geometry changes, aliasing, and bounded allocation refusal. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate rows](alternate-row-edges.json)
