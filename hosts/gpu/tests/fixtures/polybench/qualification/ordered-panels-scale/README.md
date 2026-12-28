# Ordered reductions and panel width

[Full matrix](MATRIX.md) · [All comparisons](RESULTS.md) · [Observations, build identities, independent checks and sampled disassembly](observations.json.gz)

## What the measurements establish

The previous Durbin MEDIUM entry result was 1.383× in a separate survey. Both new trials had fresh controls below C. These data do not attribute that crossing to an optimization.

* [Grouping forward and reversed spans](https://github.com/mech-lang/mech/commit/deba6070d876aec9024cbddb76440461cb2a7331) shared loop control across eight ordered terms without reassociation. All five entry estimates regressed. We [restored the previous reducer](https://github.com/mech-lang/mech/commit/5ce9fa6157878fa5383e3ff627db5d007976d729) and retained the test of four stride combinations, five seeds and 68 lengths.
* A separate [loop simplification](https://github.com/mech-lang/mech/commit/27577c376cdce96a06d51984c4282ebc8674212d) uses the low bit of the pair count after a two-pair vector prefix. At most one scalar pair remains. For EXTRALARGE, the previous comparison and loop at offsets 1644–1656 and backedge at 1760 become a shift and a bit test at 1644–1648. A taken scalar body falls through to the center test. The updated entry moved by less than 1% in four of five sizes and lost 2.2% in SMALL. The complete-call results include a 5.1% loss on MEDIUM and a 10.9% gain on MINI.
* The [panel schedule](https://github.com/mech-lang/mech/commit/a7cd8a85682b966f1256d57b7179322eb9052953) budgets vector registers for all column factors, running sums, row coefficients, two loads and one product. The resulting width uses pairs of packed loads when possible. The cache model recomputes the band height for this width. With two updates the column step changes from eight to twelve cells. The SMALL example traverses ten panels instead of fifteen. That cuts the number of row-pair iterations from 900 to 600. It still writes and reads back all 14,400 updated cells. The sampled code for both executables reached the matrix stores. The profiles are diagnostics, separate from all timing observations.

The wider panels improved SMALL, LARGE and EXTRALARGE GEMVER at both boundaries. MEDIUM regressed on both and MINI entry regressed. The MINI entry point is tied at the available timer resolution. None of the results here is a confidence assessment.

## Transfer and numerical checks

The [independent reflection cases](../../../../../../../scripts/test-polybench-proof-transfer.py) include a contrast filter, a changed mixture and a cross-pair dependency. The dependency prevents the pair schedule. The original and decoded forms agreed exactly with each other and with their oracle. The [independent calibration chains](../../../../../../../scripts/numeric-scale/test_private_products.py) exercised six rectangular programs and 30 combinations of inputs including signed zero, malformed shapes, overflow and an escaping result. The tests compare both timing interfaces, check regular values against an ordered scalar evaluation and exercise reservation failures.

Every measured Mech live-out matched its paired Mech control bitwise. The C comparison uses the unchanged finite-value check. The archive includes raw live-outs for the smaller GEMVER cases and verifies the larger cases against the survey records. All source programs, shape configurations, timing boundaries and strict C controls were held fixed.

## Reproduction

Use the [common setup](../vector-tiles-scale/README.md) and run

```bash
build_scale_cli c6d5c9c858 durbin gemver
build_scale_cli deba6070d8 durbin
build_scale_cli 27577c376c durbin
build_scale_cli a7cd8a8568
match_scale c6d5c9c858 deba6070d8 durbin streams34 12 --size mini --size small --size medium --size large --size extralarge
match_scale c6d5c9c858 27577c376c durbin tail35 12 --size mini --size small --size medium --size large --size extralarge
match_scale c6d5c9c858 a7cd8a8568 gemver panel36 18 --size mini --size small --size medium
match_scale c6d5c9c858 a7cd8a8568 gemver panel36L 3 --size large
match_scale c6d5c9c858 a7cd8a8568 gemver panel36XL 1 --size extralarge
python3 "$s/test_private_products.py" --before "$w/cli-c6d5c9c858" --after "$w/cli-a7cd8a8568" --out "$w/testPanel36.json"
python3 "$s/check_liveouts.py" "$w/apps-a7cd8a8568" "$w/liveouts.json" "$w/panel36"
python3 "$s/check_numeric_symbol.py" "$w/apps-c6d5c9c858/extralarge/durbin" \
  mech_compact_numeric_4 624913323a54ec8627a4f718157a0434ca59b31db35d1f040ede98be9f1b411b "$w/reach34old.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-deba6070d8/extralarge/durbin" \
  mech_compact_numeric_4 624913323a54ec8627a4f718157a0434ca59b31db35d1f040ede98be9f1b411b "$w/reach34.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-27577c376c/extralarge/durbin" \
  mech_compact_numeric_4 624913323a54ec8627a4f718157a0434ca59b31db35d1f040ede98be9f1b411b "$w/reach35.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-27577c376c/mini/durbin" \
  mech_compact_numeric_4 4e1969a5879440e08d2c065f8f25a3a98667e37276c62cb642cfa5810068dd89 "$w/reach35short.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-c6d5c9c858/small/gemver" \
  mech_compact_closed_v2_updated_products_2 d16b0f64e8b7851f548f214d1ab62441e1a1f938bff0ffebd921ee9fb64f9141 "$w/reach36old.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-a7cd8a8568/small/gemver" \
  mech_compact_closed_v2_updated_products_2 d16b0f64e8b7851f548f214d1ab62441e1a1f938bff0ffebd921ee9fb64f9141 "$w/reach36.json" --launches 256 --interval-us 10
(
  cd "$w/src-27577c376c"
  cargo test -j 4 --release -p mech-gpu --features canonical-native-program,jit \
    --config profile.release.package.mech-gpu.opt-level=0 --lib -- --test-threads=3 \
    ordered_products_preserve compact_reflected_map_counts exact_scaling_uses_one_add \
    numeric_product_rows_runtime numeric_product_quartets_runtime numeric_product_epilogues \
    numeric_phase_magnitude affine_map_cells_direct
  cargo build -j 4 --release -p mech-gpu --features canonical-native-program,jit \
    --example polybench_qualification --config profile.release.package.mech-gpu.opt-level=0
  python3 scripts/test-polybench-proof-transfer.py --driver "$w/tools/release/examples/polybench_qualification" \
    --out "$w/transfer35" --case mirror-contrast --case cross-pair-read --case reflected-mixing
)
```

Regenerate the reports with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/ordered-panels-scale" \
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
  --previous "$q/dense-stages-scale"
```
