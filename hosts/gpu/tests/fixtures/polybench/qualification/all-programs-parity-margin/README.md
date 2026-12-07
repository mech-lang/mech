# PolyBench parity margin

Compiler commit `586b9f03d814013810b27a0154b13f8833e2e2e0`. The comparison used fresh runs of the prior and candidate executables against the same strict C controls. All 30 cases formed one set. Both clocks used the established thin host and verified every measured output.

## Staggered rows

The compiler proves that two consecutive private rows execute the same point expression, that the row transition only advances the row and restores the starting column, and that a lag derived from the stencil offsets preserves read dependencies. The SIMD body retains each cell’s original operation order. Both rows and the reached column interval are admitted before the first reordered store.

For the 40×40 Seidel input over 20 sweeps, 13,680 two-lane steps cover 27,360 of 28,880 points. The number of reached floating-point division instructions falls from 28,880 to 15,200. The numerical function grows from 1,556 to 2,220 bytes and keeps its 144-byte stack frame. The phase uses its admitted private matrix.

The 7×9 witness compares the two compilers over 16,476 original and decoded calls with ordinary, bounded and denied allocation. It exercises partial rows, small and invalid extents, signed zero, and nonfinite values. The SIMD body is present in both witness Objects. A second witness that advances by two rows produces byte-identical Objects on both compilers. All 30 benchmark outputs in both source forms match the prior compiler bit for bit. [Qualification](qualification.json)

## Matched results

The focused probe uses five sweeps. The full-suite comparison uses three fresh sweeps with 24 balanced A/B/C blocks per case and boundary. A ratio below 1× is a win. Each benchmark has equal weight in the geometric mean.

| Measurement | Previous Mech/C | Current Mech/C | Speedup | Previous wins | Current wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| All 30 complete call | 0.82402× | 0.82750× | -0.42% | 30/30 | 30/30 |
| Seidel complete call, full suite | 0.99933× | 0.93805× | +6.53% | | |
| Seidel complete call, focused | 1.00102× | 0.94461× | +5.97% | | |
| All 30 compiled entry | 0.84999× | 0.84686× | +0.37% | 29/30 | 29/30 |
| Seidel compiled entry, full suite | 0.98893× | 0.92780× | +6.59% | | |
| Seidel compiled entry, focused | 1.00922× | 0.94907× | +6.34% | | |

Seidel 2D is the only changed Object and timing executable. The identical-binary control and the other 29 executables in the full comparison provide a measure of run-to-run variation.

## Earlier experiments in this pass

| Compiled-entry experiment | Previous Mech/C | Candidate Mech/C | Speedup |
| --- | ---: | ---: | ---: |
| 2mm two-term loop | 0.98552× | 1.04825× | -5.98% |
| 2mm smaller two-term tile | 0.89098× | 0.89056× | +0.05% |
| Seidel paired frontier loads | 0.97938× | 0.98197× | -0.26% |

The first 2mm schedule reduced reduction-loop trips from 304 to 144 but added five vector spills and five reloads per row pair. Restricting it to the smaller tile removed the added spills and yielded an inconclusive timing effect. Seidel’s paired loads cut three load instructions per two cells and left the serial arithmetic dependency in place.

## All 30 programs

| Benchmark | Previous entry | Current entry | Speedup | Previous complete | Current complete | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2mm | 1.01185× | 1.00402× | +0.78% | 0.83201× | 0.84371× | -1.39% |
| durbin | 0.96107× | 0.97220× | -1.14% | 0.96989× | 0.97854× | -0.88% |
| gramschmidt | 0.97794× | 0.97203× | +0.61% | 0.99598× | 0.99952× | -0.35% |
| 3mm | 0.98881× | 0.96920× | +2.02% | 0.77030× | 0.76765× | +0.34% |
| correlation | 0.95301× | 0.96791× | -1.54% | 0.89333× | 0.83792× | +6.61% |
| trisolv | 0.92869× | 0.96366× | -3.63% | 0.79064× | 0.82652× | -4.34% |
| fdtd-2d | 0.95020× | 0.95210× | -0.20% | 0.98307× | 0.98004× | +0.31% |
| floyd-warshall | 0.94803× | 0.95130× | -0.34% | 0.94027× | 0.94580× | -0.58% |
| deriche | 0.92861× | 0.94347× | -1.58% | 0.93461× | 0.92680× | +0.84% |
| ludcmp | 0.93974× | 0.93504× | +0.50% | 0.84454× | 0.85356× | -1.06% |
| seidel-2d | 0.98893× | 0.92780× | +6.59% | 0.99933× | 0.93805× | +6.53% |
| adi | 0.93092× | 0.92189× | +0.98% | 0.93155× | 0.93704× | -0.59% |
| atax | 0.85398× | 0.89479× | -4.56% | 0.71235× | 0.70826× | +0.58% |
| jacobi-2d | 0.89340× | 0.88088× | +1.42% | 0.98229× | 0.98402× | -0.18% |
| gesummv | 0.86424× | 0.86591× | -0.19% | 0.71615× | 0.76068× | -5.85% |
| symm | 0.87999× | 0.86442× | +1.80% | 0.90378× | 0.96208× | -6.06% |
| jacobi-1d | 0.84468× | 0.85886× | -1.65% | 0.84601× | 0.86084× | -1.72% |
| covariance | 0.86393× | 0.85623× | +0.90% | 0.58086× | 0.59833× | -2.92% |
| cholesky | 0.86741× | 0.84919× | +2.15% | 0.96054× | 0.95639× | +0.43% |
| heat-3d | 0.84849× | 0.84094× | +0.90% | 0.89349× | 0.87889× | +1.66% |
| nussinov | 0.85000× | 0.83918× | +1.29% | 0.85451× | 0.87736× | -2.60% |
| syr2k | 0.83192× | 0.82137× | +1.28% | 0.71355× | 0.73248× | -2.58% |
| gemver | 0.80531× | 0.81618× | -1.33% | 0.94123× | 0.95684× | -1.63% |
| mvt | 0.80588× | 0.76240× | +5.70% | 0.99385× | 0.99978× | -0.59% |
| syrk | 0.75145× | 0.75402× | -0.34% | 0.64008× | 0.68223× | -6.18% |
| lu | 0.69361× | 0.68919× | +0.64% | 0.69287× | 0.69748× | -0.66% |
| doitgen | 0.64473× | 0.67738× | -4.82% | 0.67490× | 0.64115× | +5.26% |
| bicg | 0.66533× | 0.64829× | +2.63% | 0.57439× | 0.56998× | +0.77% |
| gemm | 0.64162× | 0.63858× | +0.48% | 0.69951× | 0.67960× | +2.93% |
| trmm | 0.61723× | 0.60165× | +2.59% | 0.77271× | 0.75207× | +2.74% |

Run `python3 verify.py` in this directory to recompute the tables from the timing observations and check the recorded evidence hashes.
