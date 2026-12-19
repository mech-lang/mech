# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## durbin · [c6d5c9c858](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67) → [deba6070d8](https://github.com/mech-lang/mech/commit/deba6070d876aec9024cbddb76440461cb2a7331)

12 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.885× | 0.935× | -5.3% | 0.530× | 0.564× | -6.0% |
| SMALL | 0.930× | 0.933× | -0.3% | 0.897× | 0.874× | +2.6% |
| MEDIUM | 0.842× | 0.850× | -1.0% | 0.829× | 0.829× | +0.0% |
| LARGE | 0.826× | 0.836× | -1.2% | 0.832× | 0.843× | -1.3% |
| EXTRALARGE | 0.815× | 0.825× | -1.2% | 0.815× | 0.816× | -0.1% |

## durbin · [c6d5c9c858](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67) → [27577c376c](https://github.com/mech-lang/mech/commit/27577c376cdce96a06d51984c4282ebc8674212d)

12 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.915× | 0.915× | +0.0% | 0.555× | 0.500× | +10.9% |
| SMALL | 0.930× | 0.952× | -2.2% | 0.886× | 0.897× | -1.2% |
| MEDIUM | 0.885× | 0.882× | +0.4% | 0.862× | 0.908× | -5.1% |
| LARGE | 0.816× | 0.811× | +0.6% | 0.811× | 0.806× | +0.6% |
| EXTRALARGE | 0.814× | 0.813× | +0.1% | 0.807× | 0.806× | +0.1% |

## gemver · [c6d5c9c858](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67) → [a7cd8a8568](https://github.com/mech-lang/mech/commit/a7cd8a85682b966f1256d57b7179322eb9052953)

18 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.911× | 1.000× | -8.9% | 1.040× | 0.990× | +5.1% |
| SMALL | 1.262× | 1.105× | +14.2% | 1.346× | 1.169× | +15.1% |
| MEDIUM | 0.690× | 0.744× | -7.4% | 0.707× | 0.766× | -7.7% |

## gemver · [c6d5c9c858](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67) → [a7cd8a8568](https://github.com/mech-lang/mech/commit/a7cd8a85682b966f1256d57b7179322eb9052953)

3 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.533× | 0.436× | +22.3% | 0.526× | 0.428× | +22.9% |

## gemver · [c6d5c9c858](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67) → [a7cd8a8568](https://github.com/mech-lang/mech/commit/a7cd8a85682b966f1256d57b7179322eb9052953)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| EXTRALARGE | 0.321× | 0.254× | +26.4% | 0.301× | 0.233× | +28.9% |

The [final build](https://github.com/mech-lang/mech/commit/a7cd8a85682b966f1256d57b7179322eb9052953) changed 10 of 150 applications. The other 140 retained identical object and executable hashes.
