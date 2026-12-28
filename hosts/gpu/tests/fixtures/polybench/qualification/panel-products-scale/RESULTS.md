# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## gemver · [21eb55be17](https://github.com/mech-lang/mech/commit/21eb55be176537241c27775b182aa4392c5a66e2) → [3a6b83725a](https://github.com/mech-lang/mech/commit/3a6b83725abbd4b131686733b9f2216d6088d1e1)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| SMALL | 1.439× | 1.071× | +34.3% | 1.244× | 1.333× | -6.6% |
| MEDIUM | 0.528× | 0.560× | -5.8% | 0.609× | 0.565× | +7.7% |

## gemver · [21eb55be17](https://github.com/mech-lang/mech/commit/21eb55be176537241c27775b182aa4392c5a66e2) → [3a6b83725a](https://github.com/mech-lang/mech/commit/3a6b83725abbd4b131686733b9f2216d6088d1e1)

3 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.681× | 0.544× | +25.1% | 0.672× | 0.539× | +24.6% |

## gemver · [21eb55be17](https://github.com/mech-lang/mech/commit/21eb55be176537241c27775b182aa4392c5a66e2) → [3a6b83725a](https://github.com/mech-lang/mech/commit/3a6b83725abbd4b131686733b9f2216d6088d1e1)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| EXTRALARGE | 0.430× | 0.320× | +34.0% | 0.413× | 0.306× | +34.8% |

## gemm · [3a6b83725a](https://github.com/mech-lang/mech/commit/3a6b83725abbd4b131686733b9f2216d6088d1e1) → [2d83d388e7](https://github.com/mech-lang/mech/commit/2d83d388e7b6f52399d9cf637e4f93a74364138c)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.225× | 0.919× | +33.4% | 1.483× | 0.779× | +90.2% |
| SMALL | 1.080× | 0.811× | +33.2% | 1.092× | 0.913× | +19.5% |

## gemm · [3a6b83725a](https://github.com/mech-lang/mech/commit/3a6b83725abbd4b131686733b9f2216d6088d1e1) → [2d83d388e7](https://github.com/mech-lang/mech/commit/2d83d388e7b6f52399d9cf637e4f93a74364138c)

2 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MEDIUM | 0.893× | 0.640× | +39.6% | 0.800× | 0.501× | +59.7% |

## gemm · [3a6b83725a](https://github.com/mech-lang/mech/commit/3a6b83725abbd4b131686733b9f2216d6088d1e1) → [2d83d388e7](https://github.com/mech-lang/mech/commit/2d83d388e7b6f52399d9cf637e4f93a74364138c)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.873× | 0.594× | +47.0% | 0.860× | 0.555× | +55.0% |
| EXTRALARGE | 1.546× | 0.710× | +117.8% | 1.580× | 1.136× | +39.1% |

## mvt · [2d83d388e7](https://github.com/mech-lang/mech/commit/2d83d388e7b6f52399d9cf637e4f93a74364138c) → [4113039aee](https://github.com/mech-lang/mech/commit/4113039aeea72e9831fca82f3fa2ed8f5bb50f08)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MEDIUM | 0.537× | 0.537× | +0.1% | 0.577× | 0.549× | +5.2% |

## mvt · [2d83d388e7](https://github.com/mech-lang/mech/commit/2d83d388e7b6f52399d9cf637e4f93a74364138c) → [4113039aee](https://github.com/mech-lang/mech/commit/4113039aeea72e9831fca82f3fa2ed8f5bb50f08)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.213× | 0.326× | -34.7% | 0.170× | 0.200× | -14.7% |
| EXTRALARGE | 0.244× | 0.126× | +94.5% | 0.222× | 0.122× | +82.6% |

## bicg · [4113039aee](https://github.com/mech-lang/mech/commit/4113039aeea72e9831fca82f3fa2ed8f5bb50f08) → [31de168480](https://github.com/mech-lang/mech/commit/31de1684800af55ba3ac941ddcf74c09d13235d9)

6 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MEDIUM | 0.954× | 0.953× | +0.1% | 0.425× | 0.420× | +1.1% |

## bicg · [4113039aee](https://github.com/mech-lang/mech/commit/4113039aeea72e9831fca82f3fa2ed8f5bb50f08) → [31de168480](https://github.com/mech-lang/mech/commit/31de1684800af55ba3ac941ddcf74c09d13235d9)

1 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| LARGE | 0.509× | 0.447× | +13.7% | 0.745× | 0.404× | +84.3% |
| EXTRALARGE | 0.426× | 0.450× | -5.3% | 0.411× | 0.355× | +15.8% |

The [final build](https://github.com/mech-lang/mech/commit/31de1684800af55ba3ac941ddcf74c09d13235d9) changed 15 of 150 applications. The other 135 retained identical object and executable hashes.
