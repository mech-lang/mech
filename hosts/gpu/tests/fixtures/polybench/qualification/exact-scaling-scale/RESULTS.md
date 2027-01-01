# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## heat-3d · [f75976c93a](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) → [90b0334f5f](https://github.com/mech-lang/mech/commit/90b0334f5fa2de972258b3c413580b3cced85bf2)

9 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 1.058× | 0.947× | +11.7% | 1.059× | 0.962× | +10.1% |
| MEDIUM | 1.004× | 0.938× | +7.1% | 1.003× | 0.937× | +7.0% |

## heat-3d · [f75976c93a](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) → [90b0334f5f](https://github.com/mech-lang/mech/commit/90b0334f5fa2de972258b3c413580b3cced85bf2)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.032× | 1.012× | +2.0% | 1.032× | 1.008× | +2.4% |
| EXTRALARGE | 1.027× | 1.015× | +1.3% | 1.055× | 1.013× | +4.1% |

## heat-3d · [90b0334f5f](https://github.com/mech-lang/mech/commit/90b0334f5fa2de972258b3c413580b3cced85bf2) → [ffc85a4c17](https://github.com/mech-lang/mech/commit/ffc85a4c17b768379ee4f76bd5f1a2ef3fad3ca4)

9 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.979× | 0.841× | +16.3% | 0.974× | 0.878× | +11.0% |
| MEDIUM | 0.936× | 0.899× | +4.2% | 0.943× | 0.902× | +4.6% |

## heat-3d · [90b0334f5f](https://github.com/mech-lang/mech/commit/90b0334f5fa2de972258b3c413580b3cced85bf2) → [ffc85a4c17](https://github.com/mech-lang/mech/commit/ffc85a4c17b768379ee4f76bd5f1a2ef3fad3ca4)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 1.014× | 0.971× | +4.4% | 1.014× | 0.974× | +4.1% |
| EXTRALARGE | 1.001× | 0.999× | +0.1% | 1.039× | 0.995× | +4.4% |

The [final build](https://github.com/mech-lang/mech/commit/ffc85a4c17b768379ee4f76bd5f1a2ef3fad3ca4) changed 4 of 150 applications. The other 146 retained identical object and executable hashes.
