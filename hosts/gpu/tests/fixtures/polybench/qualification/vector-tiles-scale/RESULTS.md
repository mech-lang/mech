# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## jacobi-1d · [aad9613314](https://github.com/mech-lang/mech/commit/aad9613314995e8352c2045cd63182463688a092) → [a0fbf1835b](https://github.com/mech-lang/mech/commit/a0fbf1835b11e54a5a4adcefd6aac8068f9acc5b)

8 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 1.949× | 1.021× | +90.9% | 2.381× | 1.262× | +88.7% |
| MEDIUM | 2.976× | 1.283× | +131.9% | 3.110× | 1.452× | +114.3% |
| LARGE | 2.216× | 1.019× | +117.5% | 2.305× | 1.005× | +129.2% |
| EXTRALARGE | 2.732× | 1.038× | +163.3% | 2.714× | 1.027× | +164.3% |

## jacobi-1d · [a0fbf1835b](https://github.com/mech-lang/mech/commit/a0fbf1835b11e54a5a4adcefd6aac8068f9acc5b) → [5dac7991ff](https://github.com/mech-lang/mech/commit/5dac7991ff2b916e4f2750cbc06fc8e8fa77fda0)

8 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.936× | 0.894× | +4.8% | 1.062× | 1.094× | -2.9% |
| MEDIUM | 1.355× | 1.062× | +27.6% | 1.407× | 1.091× | +29.0% |
| LARGE | 1.023× | 0.805× | +27.1% | 1.038× | 0.798× | +30.1% |
| EXTRALARGE | 1.020× | 0.788× | +29.5% | 1.019× | 0.802× | +27.1% |

## jacobi-1d · [5dac7991ff](https://github.com/mech-lang/mech/commit/5dac7991ff2b916e4f2750cbc06fc8e8fa77fda0) → [f1637c59d1](https://github.com/mech-lang/mech/commit/f1637c59d14a08b226ea51183e8df7d63ebaa1a7)

8 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 0.881× | 0.703× | +25.3% | 1.112× | 0.865× | +28.6% |
| MEDIUM | 1.087× | 0.974× | +11.6% | 1.088× | 0.787× | +38.3% |
| LARGE | 0.849× | 0.789× | +7.7% | 0.825× | 0.801× | +2.9% |
| EXTRALARGE | 0.794× | 0.789× | +0.7% | 0.788× | 0.801× | -1.6% |

The [final build](https://github.com/mech-lang/mech/commit/f1637c59d14a08b226ea51183e8df7d63ebaa1a7) changed 4 of 150 applications. The other 146 retained identical object and executable hashes.
