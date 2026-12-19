# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## heat-3d · [79a6be66d4](https://github.com/mech-lang/mech/commit/79a6be66d45530c5d515ddec84ee051bf36a9756) → [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.747× | 0.740× | +1.0% | 0.768× | 0.744× | +3.3% |
| SMALL | 1.141× | 1.079× | +5.7% | 1.095× | 1.100× | -0.5% |
| MEDIUM | 1.002× | 1.004× | -0.3% | 1.007× | 1.006× | +0.0% |

## heat-3d · [79a6be66d4](https://github.com/mech-lang/mech/commit/79a6be66d45530c5d515ddec84ee051bf36a9756) → [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.043× | 1.033× | +0.9% | 1.041× | 1.037× | +0.5% |
| EXTRALARGE | 1.019× | 1.058× | -3.7% | 1.049× | 1.042× | +0.7% |

## adi · [79a6be66d4](https://github.com/mech-lang/mech/commit/79a6be66d45530c5d515ddec84ee051bf36a9756) → [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.903× | 0.929× | -2.8% | 0.925× | 0.934× | -1.0% |
| SMALL | 0.407× | 0.402× | +1.3% | 0.403× | 0.401× | +0.4% |
| MEDIUM | 0.263× | 0.263× | -0.3% | 0.263× | 0.264× | -0.4% |

## adi · [79a6be66d4](https://github.com/mech-lang/mech/commit/79a6be66d45530c5d515ddec84ee051bf36a9756) → [44761776a2](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.311× | 0.308× | +0.7% | 0.307× | 0.309× | -0.7% |
| EXTRALARGE | 0.327× | 0.325× | +0.8% | 0.325× | 0.322× | +1.0% |

The [final build](https://github.com/mech-lang/mech/commit/44761776a23c6582c45cc6726f6a1c03743d028e) changed 10 of 150 applications. The other 140 retained identical object and executable hashes.
