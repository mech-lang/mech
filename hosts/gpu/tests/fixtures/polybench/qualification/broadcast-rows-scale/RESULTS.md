# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## floyd-warshall · [cd3756093a](https://github.com/mech-lang/mech/commit/cd3756093aea037b926c9b4eee65c1e6b6bc286e) → [21eb55be17](https://github.com/mech-lang/mech/commit/21eb55be176537241c27775b182aa4392c5a66e2)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.043× | 0.934× | +11.7% | 0.915× | 0.971× | -5.7% |
| SMALL | 0.771× | 0.720× | +7.1% | 0.771× | 0.714× | +8.0% |

## floyd-warshall · [cd3756093a](https://github.com/mech-lang/mech/commit/cd3756093aea037b926c9b4eee65c1e6b6bc286e) → [21eb55be17](https://github.com/mech-lang/mech/commit/21eb55be176537241c27775b182aa4392c5a66e2)

2 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MEDIUM | 0.790× | 0.752× | +5.0% | 0.783× | 0.743× | +5.5% |

## floyd-warshall · [cd3756093a](https://github.com/mech-lang/mech/commit/cd3756093aea037b926c9b4eee65c1e6b6bc286e) → [21eb55be17](https://github.com/mech-lang/mech/commit/21eb55be176537241c27775b182aa4392c5a66e2)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.206× | 0.947× | +27.4% | 1.224× | 0.934× | +31.1% |
| EXTRALARGE | 1.122× | 0.876× | +28.1% | 1.123× | 0.883× | +27.3% |

The [final build](https://github.com/mech-lang/mech/commit/21eb55be176537241c27775b182aa4392c5a66e2) changed 5 of 150 applications. The other 145 retained identical object and executable hashes.
