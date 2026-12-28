# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## heat-3d · [4ab6b73803](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) → [6eb1cc5b68](https://github.com/mech-lang/mech/commit/6eb1cc5b68a970ec4b8580f39c0de16a30081487)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 1.118× | 1.056× | +5.9% | 1.075× | 1.076× | -0.1% |
| MEDIUM | 1.007× | 1.023× | -1.6% | 1.007× | 1.029× | -2.1% |

## jacobi-2d · [4ab6b73803](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) → [6eb1cc5b68](https://github.com/mech-lang/mech/commit/6eb1cc5b68a970ec4b8580f39c0de16a30081487)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.794× | 0.755× | +5.2% | 0.899× | 0.910× | -1.3% |
| MEDIUM | 1.000× | 1.243× | -19.5% | 1.020× | 1.254× | -18.7% |

## jacobi-2d · [4ab6b73803](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) → [6eb1cc5b68](https://github.com/mech-lang/mech/commit/6eb1cc5b68a970ec4b8580f39c0de16a30081487)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.032× | 1.204× | -14.2% | 1.027× | 1.201× | -14.4% |

## heat-3d · [4ab6b73803](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) → [6eb1cc5b68](https://github.com/mech-lang/mech/commit/6eb1cc5b68a970ec4b8580f39c0de16a30081487)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.015× | 1.018× | -0.3% | 1.014× | 1.017× | -0.3% |

The [final build](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) changed 0 of 150 applications. The other 150 retained identical object and executable hashes.
