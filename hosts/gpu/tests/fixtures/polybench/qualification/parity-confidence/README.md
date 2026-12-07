# PolyBench parity with confidence intervals

A benchmark clears parity when the upper endpoint of its two-sided 95% Mech/C interval is strictly below 1.0. Apply this rule separately to each of the 30 programs and independently at each timing boundary. The full-set geometric mean remains a description of overall runtime.

For one sweep, divide the median of the 24 candidate timings by the median of the 24 strict C timings. Take an equal-weight geometric mean of those ratios across the full planned campaign. The interval uses 10,000 paired bootstrap draws. Each draw resamples sweeps and resamples the matched baseline, candidate and C blocks within their balanced six-block epochs. All cases share the bootstrap draw plan.

Freeze the measured workers, timing boundaries and number of sweeps before the comparison. Verify outputs and pool every planned sweep. A subsequent compiler change starts a fresh matched comparison.

## Baseline

The published paired stencil row campaign uses compiler `d2e5a57c447166c8d1f5650271761abda6eb256b` and contains six sweeps. The confidence report reuses the archived observations.

| Boundary | Full-set Mech/C | Below C at 95% | Remaining benchmark | Mech/C | 95% interval |
| --- | ---: | ---: | --- | ---: | ---: |
| Compiled entry | 0.829× | 29/30 | 2mm | 0.994× | 0.947×–1.027× |
| Complete call | 0.800× | 29/30 | MVT | 0.938× | 0.887×–1.003× |

The [per-benchmark report](paired-stencil-rows.json) includes the paired speedup intervals and both arms’ absolute ratios. The [original campaign](../all-programs-parity-margin/paired-stencil-row-groups/README.md) contains the executable identities and the timing archive.

Run the report from the repository root.

```sh
python3 scripts/report-polybench-confidence.py   hosts/gpu/tests/fixtures/polybench/qualification/all-programs-parity-margin/paired-stencil-row-groups   --study paired-rows-full-suite
```
