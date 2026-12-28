# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gemver · [6cde09bb2b](https://github.com/mech-lang/mech/commit/6cde09bb2b4d8645052e5bdb6992d45e1216b8b8) → [1f46227e5d](https://github.com/mech-lang/mech/commit/1f46227e5d84f1e4c479dd230e535edd7cbfd614)

48 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.899× | 0.944× | -4.7% | 0.955× | 0.978× | -2.3% |

## gemver · [6cde09bb2b](https://github.com/mech-lang/mech/commit/6cde09bb2b4d8645052e5bdb6992d45e1216b8b8) → [c9c3bab1e5](https://github.com/mech-lang/mech/commit/c9c3bab1e5954ff3b4384eb0d2e701c7e6084d10)

48 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.944× | 0.933× | +1.2% | 1.033× | 1.000× | +3.4% |
| SMALL | 0.734× | 0.748× | -1.9% | 0.776× | 0.763× | +1.7% |

The [final build](https://github.com/mech-lang/mech/commit/c9c3bab1e5954ff3b4384eb0d2e701c7e6084d10) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
