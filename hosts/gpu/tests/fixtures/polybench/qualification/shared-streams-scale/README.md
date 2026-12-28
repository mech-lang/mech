# Sharing a contiguous input across more independent reductions

[All comparisons](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Observations, independent tests and profile](observations.json.gz)

The inner loop of two matrix products with a common input column can hold four independent SIMD sums on AArch64. Each lane retains positive-zero initialization and adds terms in source order. Each full group now computes four rows from each matrix. The group shares one input vector load across eight streams. It previously used two copies of that load and two loop branches. The smaller loops consume the remaining rows and odd terms. The measured ordinary entry still receives and validates its runtime shapes.

The archived EXTRALARGE profile reached the linked loop with a common load at offset 1112 and eight row loads at 1116 through 1144. The sample at offset 1256 reached the backedge. This separate execution reproduced the timed output digest. Six samples establish execution only.

The [independent programs](../../../../../../../scripts/numeric-scale/test_shared_input.py) use subtraction, multiplication and division, with a range of row and reduction tails. The two programs with different right operands kept their original executable hashes. The other six selected the shared operation. All 32 variants preserved the ordinary results or refusals at both boundaries. For finite cases a separate scalar evaluation checks binary64 encodings.

All five entries and complete calls fell below C. The matched MEDIUM entry improved from 0.515× to 0.352×. Its preceding single observation was above C. The compiler change cannot account for that entire historical difference. The MINI complete call, SMALL entry and both LARGE measurements regressed. All results are descriptive. The rebuild kept 145 object and application pairs identical to the [previous matrix](../panel-products-scale/MATRIX.md). The current aggregate includes those retained observations.

## Reproduction

Use the [shared setup](../vector-tiles-scale/README.md) and run

```bash
build_scale_cli 31de168480 gesummv
build_scale_cli 0cf6eca236
match_scale 31de168480 0cf6eca236 gesummv shared26 8 --size mini --size small --size medium
match_scale 31de168480 0cf6eca236 gesummv shared26L 2 --size large --size extralarge
python3 "$s/test_shared_input.py" --before "$w/cli-31de168480" --after "$w/cli-0cf6eca236" --out "$w/testshared26.json"
python3 "$s/check_liveouts.py" "$w/apps-0cf6eca236" "$w/liveouts.json" "$w/shared26"
python3 "$s/check_numeric_symbol.py" "$w/apps-0cf6eca236/extralarge/gesummv" \
   mech_compact_borrowed_f64_packet_v1 ce077beb54066317004499c01a7c4bc042172ef5a77fded4e06ca46a87adf8e7 "$w/reach26.json"
```

Regenerate the published reports from the committed observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/shared-streams-scale" \
  --previous "$q/vector-tiles-scale" \
  --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" \
  --previous "$q/generator-storage-scale" \
  --previous "$q/staged-reductions-scale" \
  --previous "$q/connected-storage-scale" \
  --previous "$q/broadcast-rows-scale" \
  --previous "$q/panel-products-scale"
```
