# Completing the EXTRALARGE call measurements

[All twelve new comparisons](RESULTS.md) · [Matrix for the original executables](MATRIX.md) · [Plan, observations, checks and build identities](observations.json.gz)

The original [five-size survey](../full-scale/README.md) prioritized compiled entry for the most expensive cases. The two timing boundaries require separate launches. Subsequent matched experiments measured both boundaries where an executable changed. Twelve EXTRALARGE complete calls remained unmeasured after the [affine row work](../neighbor-loads-scale/README.md).

The supplemental run used the [same compiler](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) and exactly the earlier application and object hashes. The controller enumerated missing measurements before launch and kept only those jobs from the initial seeded schedule. Each job ran once against a fresh strict Clang C control with no timeout. Each recorded ratio is a point estimate. The supplement leaves all previous ratios in place, including results above one. It adds no evidence about the speedup of a compiler change.

The controller checked executable hashes before and after execution and compared the two C result streams from warm-up and measurement. The verifier examined every output value. Replay checks the input, both complete output digests and validation summary against the earlier entry survey. It also checks the order and completeness of the journal and rejects a duplicate or any attempt to replace a measured result.

All twelve complete calls were below one. The verifier checked 147,700,000 values. Seven programs matched C bit for bit. SYMM, SYR2K, SYRK, LU and Cholesky reproduced their previous differences from C. The largest absolute difference was 3.56 × 10⁻¹¹. The [unchanged verifier](../../../../../../../scripts/numeric-scale/check_stream.rs) requires finite values and an absolute difference no larger than the greater of 10⁻⁹ and 10⁻¹⁰ times the larger magnitude.

The [subsequent scaling work](../scale-renewal/README.md) changes different executables. Its matrix incorporates these twelve measurements after checking both hashes again.

## Reproduction

Use the [common setup and shell functions](../vector-tiles-scale/README.md) on Apple silicon. The original schedule used the accepted compiler through the affine row work. The intervening [product experiments](../product-pressure-scale/README.md) changed no retained binaries or ratios.

```bash
build_scale_cli f75976c93a
python3 "$s/scale_missing.py" --build "$w/apps-f75976c93a" --out "$w/missing43" \
  --revision f75976c93a3f5c57d2622441a4b8453f97471a88 --verifier "$w/verifier" \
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
  --previous "$q/last-use-panels-scale" \
  --previous "$q/panel-placement-scale" \
  --previous "$q/neighbor-loads-scale"
```

From the repository root, verify the saved observations and regenerate the tables with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/completed-calls-scale" \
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
  --previous "$q/last-use-panels-scale" \
  --previous "$q/panel-placement-scale" \
  --previous "$q/neighbor-loads-scale" \
  --previous "$q/product-pressure-scale"
python3 "$s/test_scale_missing.py"
python3 "$s/test_scale_report.py"
```
