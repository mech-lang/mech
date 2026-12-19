# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gemver · [9162e90fd2](https://github.com/mech-lang/mech/commit/9162e90fd24bd241514e1a7de515aa56111961e7) → [ca9bca804a](https://github.com/mech-lang/mech/commit/ca9bca804aa673bd54efe31e3a69108b68d026fa)

24 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.034× | 1.023× | +1.1% | 1.031× | 0.948× | +8.8% |
| SMALL | 0.815× | 0.751× | +8.5% | 0.771× | 0.736× | +4.8% |

The [final build](https://github.com/mech-lang/mech/commit/ca9bca804aa673bd54efe31e3a69108b68d026fa) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
