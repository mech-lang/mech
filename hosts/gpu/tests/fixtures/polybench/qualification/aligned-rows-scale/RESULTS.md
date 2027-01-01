# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## heat-3d · [4ab6b73803](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) → [6c19c73760](https://github.com/mech-lang/mech/commit/6c19c737609c20b79455ce37dd285925a79b1ad2)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 1.044× | 1.226× | -14.8% | 1.087× | 1.263× | -13.9% |
| MEDIUM | 1.005× | 1.074× | -6.4% | 1.014× | 1.075× | -5.7% |

## jacobi-2d · [4ab6b73803](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) → [6c19c73760](https://github.com/mech-lang/mech/commit/6c19c737609c20b79455ce37dd285925a79b1ad2)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.818× | 0.793× | +3.1% | 0.871× | 0.927× | -6.1% |
| MEDIUM | 1.009× | 1.282× | -21.3% | 1.005× | 1.281× | -21.5% |

## jacobi-2d · [4ab6b73803](https://github.com/mech-lang/mech/commit/4ab6b73803ab92940a08eade4acb36927e60179f) → [6c19c73760](https://github.com/mech-lang/mech/commit/6c19c737609c20b79455ce37dd285925a79b1ad2)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.014× | 0.921× | +10.1% | 1.029× | 0.936× | +10.0% |

The [final build](https://github.com/mech-lang/mech/commit/a4bf359e278776e1b8a2bf457ff09719d64c3234) changed 1 of 150 applications. The other 149 retained identical object and executable hashes.
