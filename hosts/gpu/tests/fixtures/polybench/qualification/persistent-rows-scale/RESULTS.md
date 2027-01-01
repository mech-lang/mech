# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## fdtd-2d · [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) → [f7c88aef9f](https://github.com/mech-lang/mech/commit/f7c88aef9fba997e56e59f162501db3bf4ca8d84)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.911× | 0.895× | +1.8% | 0.949× | 1.034× | -8.2% |
| MEDIUM | 1.085× | 1.087× | -0.1% | 1.081× | 1.086× | -0.5% |

## fdtd-2d · [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) → [f7c88aef9f](https://github.com/mech-lang/mech/commit/f7c88aef9fba997e56e59f162501db3bf4ca8d84)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.965× | 0.976× | -1.0% | 0.942× | 0.949× | -0.8% |
| EXTRALARGE | 1.081× | 1.088× | -0.6% | 1.116× | 1.098× | +1.6% |

## heat-3d · [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) → [dbf90d529b](https://github.com/mech-lang/mech/commit/dbf90d529bb456ba74ba6bf109120ec58459b851)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.740× | 0.760× | -2.7% | 0.808× | 0.862× | -6.2% |
| SMALL | 1.109× | 1.019× | +8.8% | 1.062× | 1.084× | -2.0% |
| MEDIUM | 1.011× | 0.999× | +1.2% | 1.006× | 1.006× | +0.0% |

## heat-3d · [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) → [dbf90d529b](https://github.com/mech-lang/mech/commit/dbf90d529bb456ba74ba6bf109120ec58459b851)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.014× | 1.038× | -2.3% | 1.018× | 1.041× | -2.2% |
| EXTRALARGE | 0.993× | 1.086× | -8.5% | 1.021× | 1.048× | -2.6% |

## fdtd-2d · [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) → [79a6be66d4](https://github.com/mech-lang/mech/commit/79a6be66d45530c5d515ddec84ee051bf36a9756)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.941× | 0.931× | +1.1% | 0.989× | 0.937× | +5.6% |
| MEDIUM | 1.095× | 1.017× | +7.7% | 1.077× | 1.012× | +6.3% |

## fdtd-2d · [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) → [79a6be66d4](https://github.com/mech-lang/mech/commit/79a6be66d45530c5d515ddec84ee051bf36a9756)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.964× | 0.888× | +8.5% | 0.973× | 0.882× | +10.3% |
| EXTRALARGE | 1.111× | 1.065× | +4.3% | 1.118× | 1.094× | +2.2% |

The [final build](https://github.com/mech-lang/mech/commit/79a6be66d45530c5d515ddec84ee051bf36a9756) changed 9 of 150 applications. The other 141 retained identical object and executable hashes.
