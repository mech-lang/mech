# Seed stencil borders and validate the returned grid

Two alternating private matrix maps can start from their proved preserved borders. The first producer reads the original source directly. The first consumer then completes the returned private bank. A skipped recurrence copies the original result before publication. Shape or arithmetic refusal resumes the existing checked native path with the original inputs.

When both maps carry the same cell through arithmetic that preserves nonfinite values, every intermediate nonfinite result remains nonfinite in the returned grid. The compiler validates that grid once before publication. Nonfinite results replay the original checked operations for exact output bits. Maps without the dependency proof keep the existing magnitude admission.

| Executed work, Jacobi 2D | Previous | Current |
|---|---:|---:|
| Bytes copied into two private banks | 14,400 | 1,856 |
| Input cells scanned before the sweeps | 1,800 | 0 |
| Result cells scanned after the sweeps | 0 | 900 |
| Native numerical phase code bytes | 3,592 | 1,716 |
| Native numerical phase stack bytes | 112 | 112 |

The two banks keep their existing reservation and logical accounting. The terminal validation is based on source coordinates, the checked row geometry and the two writers' control-flow order. [Work census](executed-work.json) · [Previous reached staging code](previous-seed-path.s.txt) · [Current reached staging code](current-seed-path.s.txt)

## Matched Jacobi 2D timings

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval | Below C |
|---|---:|---:|---:|---:|---:|
| Complete call | 1.0438× | 1.0042× | +3.95% | +2.36% to +5.13% | 2/8 |
| Compiled entry | 0.9569× | 0.8930× | +7.15% | +5.89% to +8.36% | 8/8 |

Both Mech versions and strict C were timed afresh in each comparison. The pooled numbers equally weight the matched ratios of medians. [Pooled estimates](pooled-timings.json) · [Matched measurements](scores.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9865× | 0.9071× | 9/15 | 12/15 | 9/15 |
| First | Current | 0.9552× | 0.9104× | 10/15 | 12/15 | 10/15 |
| Repeat | Previous | 0.9808× | 0.8917× | 11/15 | 11/15 | 10/15 |
| Repeat | Current | 0.9603× | 0.8832× | 11/15 | 12/15 | 11/15 |

Jacobi 2D was the sole changed benchmark Object and timing worker. The December 5 parity holdout measured 15/15 at both boundaries, with geometric means of 0.8116× and 0.8511× C. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.4766× | 1.2721× |
| gemver | 1.4024× | 1.0234× |
| adi | 1.3870× | 1.4138× |
| jacobi-2d | 1.0170× | 0.9006× |
| fdtd-2d | 0.9941× | 0.9758× |
| floyd-warshall | 0.9563× | 0.9484× |
| ludcmp | 0.9190× | 0.9688× |
| heat-3d | 0.8953× | 0.8380× |
| syr2k | 0.8874× | 0.8481× |
| symm | 0.8154× | 0.8667× |
| trisolv | 0.8053× | 0.9195× |
| syrk | 0.7876× | 0.5714× |
| lu | 0.7254× | 0.6660× |
| trmm | 0.7021× | 0.5584× |
| gesummv | 0.6077× | 0.8677× |

All 30 programs matched the strict C qualification and the preceding Mech output bits in original and decoded form. The linked tests cover skipped and repeated sweeps, aliases, altered geometry, signed zeros, overflow, nonfinite values and bounded allocation. Four alternate geometries also match an independent scalar recurrence. The original and decoded source-work Objects match the previous compiler. [Qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate grids](alternate-grids.json) · [Source-work identity](source-work-object-identity.json)
