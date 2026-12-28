# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gramschmidt · [1cba8046ee](https://github.com/mech-lang/mech/commit/1cba8046eec001e2d275106aca00b818e6980544) → [daf33c9c63](https://github.com/mech-lang/mech/commit/daf33c9c639e7759f4b8f23123a1c430c1396ef8)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 2.073× | 0.317× | +554.1% | 1.970× | 0.333× | +491.8% |
| MEDIUM | 1.117× | 0.254× | +339.5% | 1.140× | 0.254× | +348.6% |

## gramschmidt · [1cba8046ee](https://github.com/mech-lang/mech/commit/1cba8046eec001e2d275106aca00b818e6980544) → [daf33c9c63](https://github.com/mech-lang/mech/commit/daf33c9c639e7759f4b8f23123a1c430c1396ef8)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.118× | 0.209× | +435.8% | 1.099× | 0.211× | +421.8% |

The [final build](https://github.com/mech-lang/mech/commit/daf33c9c639e7759f4b8f23123a1c430c1396ef8) changed 3 of 150 applications. The other 147 retained identical object and executable hashes.
