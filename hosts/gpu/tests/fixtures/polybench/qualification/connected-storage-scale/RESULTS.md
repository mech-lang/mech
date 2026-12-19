# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gemver · [daf33c9c63](https://github.com/mech-lang/mech/commit/daf33c9c639e7759f4b8f23123a1c430c1396ef8) → [cd3756093a](https://github.com/mech-lang/mech/commit/cd3756093aea037b926c9b4eee65c1e6b6bc286e)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 1.153× | 0.935× | +23.3% | 1.269× | 1.139× | +11.5% |
| MEDIUM | 0.940× | 0.652× | +44.1% | 0.959× | 0.647× | +48.2% |

## gemver · [daf33c9c63](https://github.com/mech-lang/mech/commit/daf33c9c639e7759f4b8f23123a1c430c1396ef8) → [cd3756093a](https://github.com/mech-lang/mech/commit/cd3756093aea037b926c9b4eee65c1e6b6bc286e)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.795× | 1.260× | -36.9% | 0.810× | 0.683× | +18.6% |
| EXTRALARGE | 0.583× | 0.542× | +7.5% | 0.547× | 0.381× | +43.4% |

The [final build](https://github.com/mech-lang/mech/commit/cd3756093aea037b926c9b4eee65c1e6b6bc286e) changed 4 of 150 applications. The other 146 retained identical object and executable hashes.
