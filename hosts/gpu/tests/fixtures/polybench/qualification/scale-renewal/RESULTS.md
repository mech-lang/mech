# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## heat-3d · [ffc85a4c17](https://github.com/mech-lang/mech/commit/ffc85a4c17b768379ee4f76bd5f1a2ef3fad3ca4) → [d679d624f1](https://github.com/mech-lang/mech/commit/d679d624f13a2d6b5b45a2281bf637845c75b2bf)

9 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.879× | 0.915× | -3.9% | 0.871× | 0.871× | +0.0% |
| MEDIUM | 0.900× | 0.894× | +0.7% | 0.898× | 0.893× | +0.5% |

## heat-3d · [ffc85a4c17](https://github.com/mech-lang/mech/commit/ffc85a4c17b768379ee4f76bd5f1a2ef3fad3ca4) → [d679d624f1](https://github.com/mech-lang/mech/commit/d679d624f13a2d6b5b45a2281bf637845c75b2bf)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.973× | 0.966× | +0.8% | 0.980× | 0.965× | +1.5% |
| EXTRALARGE | 0.942× | 0.952× | -1.0% | 0.974× | 0.979× | -0.5% |

The [final build](https://github.com/mech-lang/mech/commit/d679d624f13a2d6b5b45a2281bf637845c75b2bf) changed 4 of 150 applications. The other 146 retained identical object and executable hashes.
