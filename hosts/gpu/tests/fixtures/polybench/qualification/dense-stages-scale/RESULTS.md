# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## 3mm · [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e) → [84f293f3ed](https://github.com/mech-lang/mech/commit/84f293f3edc8d6cf7c7d3b8a2968f5acc8c501fb)

24 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.500× | 1.415× | +6.0% | 1.067× | 1.109× | -3.7% |

## heat-3d · [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e) → [344137fc72](https://github.com/mech-lang/mech/commit/344137fc72dd997c58ab371b8e1568a4c3de8644)

8 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 1.074× | 1.069× | +0.5% | 1.031× | 1.052× | -2.0% |
| MEDIUM | 1.002× | 1.010× | -0.7% | 1.003× | 1.009× | -0.7% |

## jacobi-2d · [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e) → [344137fc72](https://github.com/mech-lang/mech/commit/344137fc72dd997c58ab371b8e1568a4c3de8644)

8 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.824× | 0.804× | +2.4% | 0.921× | 0.912× | +1.0% |
| MEDIUM | 1.009× | 1.246× | -19.0% | 1.011× | 1.251× | -19.2% |

## heat-3d · [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e) → [344137fc72](https://github.com/mech-lang/mech/commit/344137fc72dd997c58ab371b8e1568a4c3de8644)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.036× | 1.042× | -0.5% | 1.040× | 1.035× | +0.5% |
| EXTRALARGE | 1.022× | 1.025× | -0.3% | 1.061× | 1.031× | +2.9% |

## jacobi-2d · [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e) → [344137fc72](https://github.com/mech-lang/mech/commit/344137fc72dd997c58ab371b8e1568a4c3de8644)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.987× | 1.102× | -10.4% | 0.968× | 1.115× | -13.2% |
| EXTRALARGE | 0.962× | 1.155× | -16.7% | 0.992× | 1.181× | -16.1% |

## 2mm · [84f293f3ed](https://github.com/mech-lang/mech/commit/84f293f3edc8d6cf7c7d3b8a2968f5acc8c501fb) → [c6d5c9c858](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67)

24 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.949× | 1.835× | +6.2% | 1.289× | 1.266× | +1.8% |

## 3mm · [84f293f3ed](https://github.com/mech-lang/mech/commit/84f293f3edc8d6cf7c7d3b8a2968f5acc8c501fb) → [c6d5c9c858](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67)

24 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.289× | 1.268× | +1.7% | 0.968× | 0.982× | -1.4% |

The [final build](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
