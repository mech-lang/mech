# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gemm · [c9c3bab1e5](https://github.com/mech-lang/mech/commit/c9c3bab1e5954ff3b4384eb0d2e701c7e6084d10) → [6eb54691e0](https://github.com/mech-lang/mech/commit/6eb54691e07446bc08b74df5d5eae9ac73a4de4d)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.597× | 0.572× | +4.3% | 0.581× | 0.568× | +2.4% |
| EXTRALARGE | 1.430× | 0.466× | +206.5% | 1.076× | 0.468× | +130.0% |

The [final build](https://github.com/mech-lang/mech/commit/6eb54691e07446bc08b74df5d5eae9ac73a4de4d) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
