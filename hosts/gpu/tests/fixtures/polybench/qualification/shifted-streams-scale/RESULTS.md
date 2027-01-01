# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## jacobi-2d · [d679d624f1](https://github.com/mech-lang/mech/commit/d679d624f13a2d6b5b45a2281bf637845c75b2bf) → [a9d71d0af9](https://github.com/mech-lang/mech/commit/a9d71d0af9dcb620836ab9f08ae36ad021f75d10)

11 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.811× | 0.822× | -1.3% | 0.899× | 0.916× | -1.9% |
| MEDIUM | 1.012× | 0.997× | +1.4% | 1.011× | 0.997× | +1.4% |

## jacobi-2d · [d679d624f1](https://github.com/mech-lang/mech/commit/d679d624f13a2d6b5b45a2281bf637845c75b2bf) → [a9d71d0af9](https://github.com/mech-lang/mech/commit/a9d71d0af9dcb620836ab9f08ae36ad021f75d10)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| EXTRALARGE | 0.972× | 0.923× | +5.3% | 0.966× | 0.959× | +0.7% |

## jacobi-2d · [a9d71d0af9](https://github.com/mech-lang/mech/commit/a9d71d0af9dcb620836ab9f08ae36ad021f75d10) → [7714d3bb9a](https://github.com/mech-lang/mech/commit/7714d3bb9a756b8a3399eb7710487e590a780ded)

11 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.826× | 0.843× | -2.0% | 0.942× | 0.966× | -2.6% |
| MEDIUM | 0.996× | 1.017× | -2.1% | 0.998× | 1.020× | -2.2% |

## jacobi-2d · [a9d71d0af9](https://github.com/mech-lang/mech/commit/a9d71d0af9dcb620836ab9f08ae36ad021f75d10) → [7714d3bb9a](https://github.com/mech-lang/mech/commit/7714d3bb9a756b8a3399eb7710487e590a780ded)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| EXTRALARGE | 0.923× | 0.939× | -1.7% | 0.921× | 0.940× | -2.0% |

The [final build](https://github.com/mech-lang/mech/commit/a9d71d0af9dcb620836ab9f08ae36ad021f75d10) changed 3 of 150 applications. The other 147 retained identical object and executable hashes.
