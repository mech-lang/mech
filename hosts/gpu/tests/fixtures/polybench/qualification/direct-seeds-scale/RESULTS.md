# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## fdtd-2d · [27b88f17c8](https://github.com/mech-lang/mech/commit/27b88f17c855472e6e473a00969736d2ca47fa49) → [fb812d0c29](https://github.com/mech-lang/mech/commit/fb812d0c29d146e1e55ad9d5113376fdb339f512)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.973× | 0.991× | -1.8% | 1.079× | 1.073× | +0.6% |

## fdtd-2d · [27b88f17c8](https://github.com/mech-lang/mech/commit/27b88f17c855472e6e473a00969736d2ca47fa49) → [7e30b50d9a](https://github.com/mech-lang/mech/commit/7e30b50d9a55402ff23284f990b2b76e09dcd9a7)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.003× | 1.012× | -0.9% | 1.078× | 0.946× | +14.0% |

The [final build](https://github.com/mech-lang/mech/commit/7e30b50d9a55402ff23284f990b2b76e09dcd9a7) changed 1 of 150 applications. The other 149 retained identical object and executable hashes.
