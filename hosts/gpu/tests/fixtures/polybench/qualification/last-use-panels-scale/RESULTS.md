# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gemver · [a7cd8a8568](https://github.com/mech-lang/mech/commit/a7cd8a85682b966f1256d57b7179322eb9052953) → [9162e90fd2](https://github.com/mech-lang/mech/commit/9162e90fd24bd241514e1a7de515aa56111961e7)

24 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.923× | 0.904× | +2.1% | 0.990× | 1.083× | -8.6% |
| SMALL | 1.023× | 0.776× | +31.7% | 1.046× | 0.736× | +42.1% |

The [final build](https://github.com/mech-lang/mech/commit/9162e90fd24bd241514e1a7de515aa56111961e7) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
