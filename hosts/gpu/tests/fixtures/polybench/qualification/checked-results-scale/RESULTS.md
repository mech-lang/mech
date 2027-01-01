# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## trmm · [ed6ac4e7c1](https://github.com/mech-lang/mech/commit/ed6ac4e7c1542bf70c656d0fab1e0b48053b05a1) → [7f2e642a16](https://github.com/mech-lang/mech/commit/7f2e642a16959f041fefd0c058e31929187d8ce1)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.992× | 0.463× | +114.5% | 0.975× | 0.468× | +108.2% |

## symm · [ed6ac4e7c1](https://github.com/mech-lang/mech/commit/ed6ac4e7c1542bf70c656d0fab1e0b48053b05a1) → [7f2e642a16](https://github.com/mech-lang/mech/commit/7f2e642a16959f041fefd0c058e31929187d8ce1)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.892× | 0.500× | +78.5% | 1.065× | 0.597× | +78.4% |

The [final build](https://github.com/mech-lang/mech/commit/7f2e642a16959f041fefd0c058e31929187d8ce1) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
