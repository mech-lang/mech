# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## fdtd-2d · [a9d71d0af9](https://github.com/mech-lang/mech/commit/a9d71d0af9dcb620836ab9f08ae36ad021f75d10) → [27b88f17c8](https://github.com/mech-lang/mech/commit/27b88f17c855472e6e473a00969736d2ca47fa49)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.817× | 0.825× | -1.0% | 0.818× | 0.818× | -0.0% |
| EXTRALARGE | 1.034× | 0.918× | +12.6% | 1.018× | 0.901× | +12.9% |

The [final build](https://github.com/mech-lang/mech/commit/27b88f17c855472e6e473a00969736d2ca47fa49) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
