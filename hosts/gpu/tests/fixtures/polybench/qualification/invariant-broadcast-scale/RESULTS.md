# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## fdtd-2d · [7e30b50d9a](https://github.com/mech-lang/mech/commit/7e30b50d9a55402ff23284f990b2b76e09dcd9a7) → [a52752ce9b](https://github.com/mech-lang/mech/commit/a52752ce9b1ac1d83473834997dc5361c59029bd)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.009× | 0.979× | +3.0% | 0.946× | 0.940× | +0.6% |
| SMALL | 0.823× | 0.820× | +0.3% | 0.860× | 0.852× | +0.9% |

The [final build](https://github.com/mech-lang/mech/commit/a52752ce9b1ac1d83473834997dc5361c59029bd) changed 2 of 150 applications. The other 148 retained identical object and executable hashes.
