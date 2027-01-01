# Matched scale measurements

[Matrix](MATRIX.md) · [Method](README.md) · [Measurements and build identities](observations.json.gz)

Each ratio divides the median for that build by the median for its concurrent strict C control. Positive speedup means less Mech time. Each block uses fresh observations on both builds, including any regressions. The results are descriptive.

## 2mm · [a52752ce9b](https://github.com/mech-lang/mech/commit/a52752ce9b1ac1d83473834997dc5361c59029bd) → [ed6ac4e7c1](https://github.com/mech-lang/mech/commit/ed6ac4e7c1542bf70c656d0fab1e0b48053b05a1)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.756× | 0.837× | +109.7% | 1.189× | 0.574× | +107.3% |

## 3mm · [a52752ce9b](https://github.com/mech-lang/mech/commit/a52752ce9b1ac1d83473834997dc5361c59029bd) → [ed6ac4e7c1](https://github.com/mech-lang/mech/commit/ed6ac4e7c1542bf70c656d0fab1e0b48053b05a1)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 1.353× | 0.764× | +77.0% | 1.005× | 0.590× | +70.4% |

## gemm · [a52752ce9b](https://github.com/mech-lang/mech/commit/a52752ce9b1ac1d83473834997dc5361c59029bd) → [ed6ac4e7c1](https://github.com/mech-lang/mech/commit/ed6ac4e7c1542bf70c656d0fab1e0b48053b05a1)

36 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.684× | 0.510× | +34.3% | 0.835× | 0.621× | +34.4% |

## gesummv · [a52752ce9b](https://github.com/mech-lang/mech/commit/a52752ce9b1ac1d83473834997dc5361c59029bd) → [ed6ac4e7c1](https://github.com/mech-lang/mech/commit/ed6ac4e7c1542bf70c656d0fab1e0b48053b05a1)

18 matched observation(s) per size and boundary.

| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MEDIUM | 0.505× | 0.492× | +2.6% | 0.570× | 0.501× | +13.7% |

The [final build](https://github.com/mech-lang/mech/commit/ed6ac4e7c1542bf70c656d0fab1e0b48053b05a1) changed 4 of 150 applications. The other 146 retained identical object and executable hashes.
