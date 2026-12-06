# Scan finite rectangular banks in SIMD groups

The rectangular phase checks four F64 values at a time by gathering their high words with a SIMD unzip. A paired group handles eight cells per loop iteration. The sign bits are masked before the unsigned maximum. Values with the same high magnitude word as the limit use the full encoding to keep the bound inclusive. The compiler declines inputs with a larger high word before entering the finite window.

| Program | Scan loop branches per call | Scan loop and tail instructions per call | Phase code bytes |
|---|---:|---:|---:|
| fdtd-2d | 910 → 227 | 6,370 → 2,501 | 4,872 → 5,128 |
| jacobi-2d | 900 → 224 | 6,300 → 2,472 | 3,388 → 3,592 |

The scans cover the same bytes and retain the existing span and shape guards. The instruction counts cover the reached scan loops and remainders. [Executed work](executed-work.json)

| Program | Boundary | Previous / C | Current / C | Speedup | 95% speedup interval | Current wins |
|---|---|---:|---:|---:|---:|---:|
| fdtd-2d | Complete call | 1.0111× | 0.9823× | +2.93% | +1.08% to +4.35% | 5/6 |
| fdtd-2d | Compiled entry | 1.0105× | 0.9855× | +2.54% | +0.98% to +3.86% | 4/6 |
| jacobi-2d | Complete call | 1.1833× | 1.1407× | +3.73% | +1.68% to +5.92% | 0/6 |
| jacobi-2d | Compiled entry | 1.0362× | 1.0089× | +2.71% | +1.33% to +4.05% | 3/6 |

The pooled ratios weight all six fresh matches equally. Each match measures both compilers and strict C afresh. [Pooled ratios](pooled.json) · [Per-match results](scores.json)

| Suite | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.9769× | 0.9308× | 11/15 | 10/15 | 9/15 |
| Optimization, full repeat | 0.9801× | 0.9191× | 11/15 | 8/15 | 8/15 |
| Parity holdout, frozen baseline | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

The full comparisons changed only the FDTD 2D and Jacobi 2D Objects. The parity holdout timings are from the frozen baseline. [Frozen results](../complete-and-compiled-entry-parity/README.md)

The full repeat's GEMVER compiled entry crossed from 0.9571× to 1.0316× C (−7.22% measured speedup). Both Mech arms used byte-identical GEMVER workers. [Full repeat](integration-repeat/optimization-entry/result.json)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.1487× | 1.4294× |
| adi | 1.3979× | 1.4168× |
| gemver | 1.3736× | 1.0316× |
| jacobi-2d | 1.1681× | 1.0277× |
| fdtd-2d | 0.9881× | 1.0030× |
| trisolv | 0.9531× | 1.0401× |
| floyd-warshall | 0.9464× | 0.9489× |
| heat-3d | 0.9117× | 0.8839× |
| syr2k | 0.9080× | 0.8162× |
| ludcmp | 0.8943× | 1.0160× |
| syrk | 0.8427× | 0.5977× |
| symm | 0.8180× | 0.8865× |
| trmm | 0.7155× | 0.5807× |
| gesummv | 0.6972× | 0.8801× |
| lu | 0.6769× | 0.6686× |

All 30 programs match strict C and reproduce their preceding output bits in both source and decoded form. Linked checks cover the FDTD 2D capture, checked fallback, zero and repeated steps, aliasing, signed zeros, NaNs, and bounded refusal. Eight independent stencil shapes exercise all packed-tail lengths and compare finite output bits with scalar reference recurrences around both signs of the magnitude limit. [Full qualification](qualification.json) · [Phase edges](phase-edges.json) · [Magnitude edges](magnitude-grid-edges.json)
