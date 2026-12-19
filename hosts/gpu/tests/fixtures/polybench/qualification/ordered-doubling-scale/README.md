# Exact binary64 scaling in the shared arithmetic emitter

[All matched observations](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Data, hashes and profile](observations.json.gz)

The arithmetic emitter follows the scalar constant or a SIMD splat through SSA aliases. For multiplication by positive two, adding the other operand to itself has the same exact result before binary64 rounding. It uses the existing SSA value twice, with no duplicate evaluation. This applies to either operand position without changing the surrounding expression. Runtime inputs, negative factors and other literals use their original multiplication. The [instruction and execution test](../../../../../src/native_artifact/compiler/tests.rs) covers scalar and packed arithmetic, zero signs, subnormals, overflow and exceptional inputs.

All ten changed executables were compared against fresh controls. The other 140 retained identical numerical objects and application hashes. Ratios are descriptive. The larger sizes have one comparison per boundary and build. A lower instruction count by itself would not establish a performance gain.

The separately sampled MEDIUM Heat-3D function contains 42 packed multiplies and 98 packed adds. Its [preceding version](../persistent-rows-scale/README.md) had 56 and 84. The change removed a constant input from the hot loop. It kept the arithmetic instruction count the same. The 18 samples in the archive establish that the linked numerical routine ran and reproduced the measured output.

Heat-3D SMALL entry improved by 5.7%, while the complete call lost 0.5%. MEDIUM entry was already 1.002× in this comparison and rose to 1.005×. The earlier 0.999× point estimate for the same control had been just below C. EXTRALARGE entry regressed 3.7%, while its complete call improved 0.7%. ADI remained below C on both boundaries across all five sizes. The change has a mixed performance effect and does not establish a new parity crossing.

## Reproduction

Use the [shared environment and build functions](../vector-tiles-scale/README.md) and run

```bash
build_scale_cli 79a6be66d4 heat-3d adi
build_scale_cli 44761776a2
match_scale 79a6be66d4 44761776a2 heat-3d double30 6 --size mini --size small --size medium
match_scale 79a6be66d4 44761776a2 heat-3d double30L 1 --size large --size extralarge
match_scale 79a6be66d4 44761776a2 adi doubleAdi30 6 --size mini --size small --size medium
match_scale 79a6be66d4 44761776a2 adi doubleAdi30L 1 --size large --size extralarge
cargo test -j 4 --release -p mech-gpu --features canonical-native-program,jit \
  --config profile.release.package.mech-gpu.opt-level=0 --lib -- --test-threads=3 \
  exact_scaling_uses_one_add numeric_product_rows_runtime numeric_product_quartets_runtime \
  numeric_product_epilogues numeric_phase_magnitude affine_map_cells_direct
python3 "$s/check_numeric_symbol.py" "$w/apps-44761776a2/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach30.json"
```

Check the archived observations and regenerate the results with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/ordered-doubling-scale" \
  --previous "$q/vector-tiles-scale" \
  --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" \
  --previous "$q/generator-storage-scale" \
  --previous "$q/staged-reductions-scale" \
  --previous "$q/connected-storage-scale" \
  --previous "$q/broadcast-rows-scale" \
  --previous "$q/panel-products-scale" \
  --previous "$q/shared-streams-scale" \
  --previous "$q/persistent-rows-scale"
```
