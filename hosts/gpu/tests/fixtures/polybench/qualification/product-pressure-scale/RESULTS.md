# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## 2mm · [f75976c93a](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) → [151ab4313c](https://github.com/mech-lang/mech/commit/151ab4313c96d53e266117558f1952ec8a67eaed)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.744× | 1.744× | +0.0% | 1.195× | 1.281× | -6.7% |

## 2mm · [f75976c93a](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) → [e08c0101ff](https://github.com/mech-lang/mech/commit/e08c0101ff41c085144f26bf52da82267182fd6a)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.575× | 1.613× | -2.3% | 1.217× | 1.217× | -0.0% |

The [final build](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) changed 0 of 150 applications. The other 150 retained identical object and executable hashes.
