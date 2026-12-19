# Register lifetimes in ordered panel consumers

[Full matrix](MATRIX.md) · [New paired comparisons](RESULTS.md) · [All observations and diagnostics](observations.json.gz)

## Evidence

The [previous compact build](../last-use-panels-scale/README.md) kept a whole strip of inputs live before performing any arithmetic in the consuming loop. The [compiler change](https://github.com/mech-lang/mech/commit/ca9bca804aa673bd54efe31e3a69108b68d026fa) keeps the common row address and the sums after each pair of columns at their source-selected positions. Other expressions remain eligible for the ordinary Cranelift optimizer. This applies to the panel reduction independently of the cell function or dimensions.

For both affected applications, a full panel processes four rows and twelve columns in the following reached loop. Offsets are relative to the profiled numerical symbol. The profiles are separate from the timing samples.

| Reached code per row group | Before | After |
|---|---:|---:|
| MINI instruction offsets | 924–1452 | 888–1316 |
| SMALL instruction offsets | 936–1464 | 900–1328 |
| Total instructions including the backedge | 133 | 108 |
| Explicit integer adds | 26 | 3 |
| Stack spill and reload instructions | 2 | 0 |
| Packed multiplies | 24 | 24 |
| Packed additions | 24 | 24 |
| Lane separation instructions | 24 | 24 |

SMALL runs 300 full row groups, removing 7,500 instructions from those bodies. MINI runs 30 full groups, removing 750. The counts omit setup and the partial panel. Both builds reserve the same private storage. The tests also compare the new compiler against the last materializing implementation on 16 other applications, 80 input variants and 15 simulated allocation denials.

All four matched comparisons improved. The MINI complete call crossed below C, while the entry remained above it on both fresh measurements. Its earlier 0.904× entry used a different measurement session. The matrix keeps the current 1.023× even though this reduces the count below parity. The 24 observations per boundary are descriptive. No statistical threshold was applied. Both Mech builds produced identical output streams, and the archived C and Mech streams pass the unchanged finite-value comparison.

## Reproduction

Use the [common setup](../vector-tiles-scale/README.md) and run

```bash
build_scale_cli a7cd8a8568 gemver
build_scale_cli 9162e90fd2 gemver
build_scale_cli ca9bca804a
python3 "$s/test_private_products.py" --before "$w/cli-a7cd8a8568" --after "$w/cli-ca9bca804a" --stream --out "$w/testPanel38.json"
match_scale 9162e90fd2 ca9bca804a gemver placement38 24 --size mini --size small
python3 "$s/check_liveouts.py" "$w/apps-ca9bca804a" "$w/liveouts.json" "$w/placement38"
python3 "$s/check_numeric_symbol.py" "$w/apps-ca9bca804a/small/gemver" \
  mech_compact_closed_v2_updated_products_2 d16b0f64e8b7851f548f214d1ab62441e1a1f938bff0ffebd921ee9fb64f9141 "$w/reach38.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-ca9bca804a/mini/gemver" \
  mech_compact_closed_v2_updated_products_2 7d802fe062266d512d5cfb67eb948ae319c95407ceb9bcc69b1125a3a544abf7 "$w/reach38mini.json" --launches 256 --interval-us 10
```

Regenerate the reports with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/panel-placement-scale" \
  --previous "$q/vector-tiles-scale" \
  --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" \
  --previous "$q/generator-storage-scale" \
  --previous "$q/staged-reductions-scale" \
  --previous "$q/connected-storage-scale" \
  --previous "$q/broadcast-rows-scale" \
  --previous "$q/panel-products-scale" \
  --previous "$q/shared-streams-scale" \
  --previous "$q/persistent-rows-scale" \
  --previous "$q/ordered-doubling-scale" \
  --previous "$q/dense-stages-scale" \
  --previous "$q/ordered-panels-scale" \
  --previous "$q/last-use-panels-scale"
```
