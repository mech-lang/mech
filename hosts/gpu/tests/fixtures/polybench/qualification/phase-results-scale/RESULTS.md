# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## trisolv · [7f2e642a16](https://github.com/mech-lang/mech/commit/7f2e642a16959f041fefd0c058e31929187d8ce1) → [6cde09bb2b](https://github.com/mech-lang/mech/commit/6cde09bb2b4d8645052e5bdb6992d45e1216b8b8)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MEDIUM | 0.686× | 0.666× | +3.1% | 0.727× | 0.689× | +5.6% |

The [final build](https://github.com/mech-lang/mech/commit/6cde09bb2b4d8645052e5bdb6992d45e1216b8b8) changed 1 of 150 applications. The other 149 retained identical object and executable hashes.
