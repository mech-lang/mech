# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## Previously unmeasured boundaries

One paired observation per missing boundary on the [published build](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88). Each input and both full output streams match the prior entry validation.

| Program | Size | Boundary | Mech/C |
|---|---|---|---:|
| trmm | EXTRALARGE | whole | 0.140× |
| symm | EXTRALARGE | whole | 0.439× |
| syr2k | EXTRALARGE | whole | 0.130× |
| covariance | EXTRALARGE | whole | 0.200× |
| syrk | EXTRALARGE | whole | 0.260× |
| correlation | EXTRALARGE | whole | 0.194× |
| doitgen | EXTRALARGE | whole | 0.117× |
| lu | EXTRALARGE | whole | 0.354× |
| seidel-2d | EXTRALARGE | whole | 0.759× |
| cholesky | EXTRALARGE | whole | 0.296× |
| gramschmidt | EXTRALARGE | whole | 0.294× |
| nussinov | EXTRALARGE | whole | 0.938× |

The [final build](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) changed 0 of 150 applications. The other 150 retained identical object and executable hashes.
