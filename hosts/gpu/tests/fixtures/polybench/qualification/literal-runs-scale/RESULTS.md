# ADI after both compiler changes

[Counted literal fills](https://github.com/mech-lang/mech/commit/5db31300da1c6c09984cf7c4a58fdc979d9a6718) · [First experiment](../selected-rows-scale/RESULTS.md) · [Profile and methods](README.md) · [Raw observations](observations.json.gz)

Each row compares the same source, shape, host and strict Clang C executable within a boundary. Lower ratios are better. MINI through MEDIUM use four observations per actor and boundary. LARGE and EXTRALARGE use one. A dash means the older compiler was omitted to avoid a costly rerun. The speedup column uses the earliest compiler actually measured in that row. All live-outs matched bit for bit. These are descriptive measurements with no confidence claim.

## Compiled entry relative to C

| Size | Original | Row staging | Both changes | Matched speedup |
|---|---:|---:|---:|---:|
| MINI | 0.882× | 0.900× | 0.881× | — |
| SMALL | 3.642× | 0.706× | 0.406× | +797.2% |
| MEDIUM | 7.111× | 0.543× | 0.277× | +2462.8% |
| LARGE | — | 0.630× | 0.314× | +100.3% |
| EXTRALARGE | — | — | 0.320× | — |

## Complete call relative to C

| Size | Original | Row staging | Both changes | Matched speedup |
|---|---:|---:|---:|---:|
| MINI | 1.039× | 0.927× | 0.971× | — |
| SMALL | 3.839× | 0.692× | 0.422× | +809.2% |
| MEDIUM | 6.936× | 0.530× | 0.270× | +2470.8% |
| LARGE | — | 0.641× | 0.311× | +106.1% |
| EXTRALARGE | — | — | 0.330× | — |

The MINI executable has the same SHA-256 digest in all three builds. Its measured differences reflect variation between launches. The LARGE speedup isolates the second change. The [previous EXTRALARGE measurements](../selected-rows-scale/RESULTS.md) are preserved separately and are excluded from matched speedups.
