# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gesummv · [31de168480](https://github.com/mech-lang/mech/commit/31de1684800af55ba3ac941ddcf74c09d13235d9) → [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7)

8 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.873× | 0.817× | +6.9% | 0.421× | 0.475× | -11.5% |
| SMALL | 0.779× | 0.785× | -0.8% | 0.737× | 0.672× | +9.7% |
| MEDIUM | 0.515× | 0.352× | +46.3% | 0.498× | 0.349× | +42.6% |

## gesummv · [31de168480](https://github.com/mech-lang/mech/commit/31de1684800af55ba3ac941ddcf74c09d13235d9) → [0cf6eca236](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7)

2 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.526× | 0.668× | -21.2% | 0.529× | 0.544× | -2.8% |
| EXTRALARGE | 0.620× | 0.472× | +31.3% | 0.610× | 0.466× | +30.9% |

The [final build](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) changed 5 of 150 applications. The other 145 retained identical object and executable hashes.
