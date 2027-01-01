# Finite windows with immutable matrix captures

A fixed rectangular map can use the shared finite-window proof when the phase reads an exact immutable F64 capture. The compiler admits its current shape and span, checks disjointness from every writable bank, and scans the capture with the staged inputs. A declined admission keeps the checked schedule. The shared budget decreases for each map and restores the checks at exhaustion. In a mixed map, only tiles with the fixed-row proof use the finite window.

FDTD 2D scans 1,820 input cells once. The resulting 127-map budget covers its 60 timed updates. The three interior sweeps remove 49,860 packed mask instructions while executing the same arithmetic. Their checked versions and the generic boundary tile remain available. The numeric phase grows from 2,912 to 5,048 code bytes and from 144 to 192 stack bytes. The three packed mask mnemonics account for 1,089 of 3,768 phase samples before the change and 14 of 2,941 after it. [Executed work](executed-work.json) · [Previous phase](previous-phase.s.txt) · [Current phase](current-phase.s.txt)

| FDTD 2D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.512× | 1.156× | +30.83% |
| Focused | Compiled entry | 1.465× | 1.126× | +30.12% |
| Confirmation | Complete call | 1.537× | 1.176× | +30.71% |
| Confirmation | Compiled entry | 1.474× | 1.102× | +33.79% |
| First full run | Complete call | 1.505× | 1.169× | +28.68% |
| First full run | Compiled entry | 1.500× | 1.161× | +29.24% |
| Full repeat | Complete call | 1.479× | 1.154× | +28.21% |
| Full repeat | Compiled entry | 1.493× | 1.157× | +28.98% |
| Pooled | Complete call | 1.508× | 1.164× | +29.60% |
| Pooled | Compiled entry | 1.483× | 1.136× | +30.52% |

The pooled ratios give equal weight to the four matched runs. The 95% matched-triple intervals for speedup are +28.00% to +32.70% on complete calls and +27.93% to +32.72% on compiled entry. [Pooled results](pooled-fdtd.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.026× | 0.964× | 9/15 | 10/15 | 8/15 |
| Optimization, full repeat | 0.998× | 0.975× | 10/15 | 7/15 | 7/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

FDTD 2D is the only changed executable at either boundary in the matched runs. The parity crossings for TRMM, GEMVER and GESUMMV in the individual comparisons came from byte-identical executables.

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.183× | 1.800× |
| adi | 1.572× | 1.525× |
| gemver | 1.531× | 1.046× |
| jacobi-2d | 1.239× | 1.114× |
| fdtd-2d | 1.154× | 1.157× |
| floyd-warshall | 0.928× | 0.954× |
| heat-3d | 0.916× | 0.895× |
| trisolv | 0.907× | 1.060× |
| ludcmp | 0.901× | 1.007× |
| syr2k | 0.901× | 0.821× |
| symm | 0.839× | 0.937× |
| syrk | 0.819× | 0.578× |
| trmm | 0.731× | 0.664× |
| lu | 0.687× | 0.683× |
| gesummv | 0.600× | 1.001× |

All 30 original and decoded programs match strict C qualification and retain their previous output bits. FDTD 2D passed 136 linked comparisons over both source forms and four heap configurations. The added cases cover capture aliasing, quiet and signaling NaNs in the capture, the magnitude threshold and a short capture with zero steps. [Full qualification](qualification.json) · [Phase checks](phase-edges.json)
