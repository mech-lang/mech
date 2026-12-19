# Ordered matrix panels on public compact builds

[Matched results](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Build identities, tests, observations and reached code](observations.json.gz)

The [previous report](../broadcast-rows-scale/README.md) had 135 entries below C. This build has 139. All 15 changed object and executable pairs match the focused builds. The other 135 pairs match the previous report exactly. These are exploratory measurements. Several comparisons have just one observation per boundary. The 13 remaining unmeasured complete calls do not count as wins.

## What changed

* When a transposed contraction consumes an updated matrix, nearby output columns reuse the same input and destination cache lines. The new schedule bounds the rows touched between successive column panels using cache-line occupancy, the number of matrices and the number of coefficient streams. The first band starts at positive zero. Later bands load private binary64 partial sums. Only the last band applies the original pointwise expression. This trades a store and reload per partial sum for a shorter distance between uses of each matrix line. It does not reduce the number of matrix elements read.
* A rectangular product with a pointwise epilogue can use the same register tile machinery as the managed path. On AArch64 one complete tile has four rows, four pairs of columns and sixteen independent vector sums. One term uses four broadcasts and two paired loads for 32 scalar outputs. Narrower and partial tiles retain the existing loops.
* The same cache footprint calculation now applies to opposing matrix-vector products with one shared traversal. Both input interfaces validate the shape before using constant strides. A dot keeps its original term order and operand order. A bias is applied once, after the final term. No intermediate is supplied by the caller.

The program-counter profiles came from separate executions of the public executables. They reached the updated contraction, the wider product tile and both shared-product interfaces. Each profile records the linked disassembly and checks the measured output digest. The profiles provide evidence of execution. Two samples in the medium rectangular product do not support time attribution.

## Outcomes and checks

All five GEMM entries improved in matched comparisons. EXTRALARGE still exceeds C on complete calls. LARGE MVT lost at both boundaries, while EXTRALARGE gained at both. EXTRALARGE BiCG lost on entry, and SMALL GEMVER lost on the complete call. MEDIUM GEMVER lost on entry. The SMALL GEMVER entry improved by 34.3% in this comparison and still missed parity. Its previous recorded point estimate had been below parity. The [results](RESULTS.md) retain every timing.

The independent tests cover 26 programs and 114 input variants, including different pointwise arithmetic, signs, partial tiles, declared and configured shapes, different bias placements, malformed dimensions, overflow and sharing exclusions. The Mech output bytes agree between both builds in every matched observation. Every observation is checked against the strict C output. Where the implementations differ in rounding, the report either independently checks the retained streams or verifies identical input, C output and Mech output hashes, validation statistics and controls against the [frozen survey](../full-scale/observations.json.gz). No historical times enter a matched comparison.

The initial MVT launch stopped before any clocks because the runner expected an untyped raw input pointer in the optional direct entry. Its plan and error are retained in `runner-refusal.json` inside the archive. The amended runner compares the full ordinary and direct binding when both hashes agree, including the typed borrowed-input declaration. The earlier runner is pinned to [its source revision](https://github.com/mech-lang/mech/blob/f132b0d7f67b46ee620e3cd735ea61f92e72039e/scripts/numeric-scale/scale_match.py). Timing code and tolerance are unchanged.

## Reproduction

Use the setup and helper functions in the [first comparison](../vector-tiles-scale/README.md) and a checkout with the pinned runner in Git history.

```bash
build_scale_cli 21eb55be17 gemver
build_scale_cli 3a6b83725a gemver gemm
build_scale_cli 2d83d388e7 gemm mvt
build_scale_cli 4113039aee mvt bicg
build_scale_cli 31de168480
match_scale 21eb55be17 3a6b83725a gemver band22 6 --size small --size medium
match_scale 21eb55be17 3a6b83725a gemver band22L 3 --size large
match_scale 21eb55be17 3a6b83725a gemver band22x 1 --size extralarge
match_scale 3a6b83725a 2d83d388e7 gemm gemm23 6 --size mini --size small
match_scale 3a6b83725a 2d83d388e7 gemm gemm23M 2 --size medium
match_scale 3a6b83725a 2d83d388e7 gemm gemm23L 1 --size large --size extralarge
match_scale 2d83d388e7 4113039aee mvt mvt24exact 6 --size medium
match_scale 2d83d388e7 4113039aee mvt mvt24L 1 --size large --size extralarge
match_scale 4113039aee 31de168480 bicg bicg25 6 --size medium
match_scale 4113039aee 31de168480 bicg bicg25L 1 --size large --size extralarge
python3 "$s/test_private_products.py" --before "$w/cli-21eb55be17" --after "$w/cli-3a6b83725a" --bands --out "$w/testbands22.json"
python3 "$s/test_product_panels.py" --before "$w/cli-3a6b83725a" --after "$w/cli-2d83d388e7" --out "$w/testpanels23.json"
python3 "$s/test_dual_contraction.py" --before "$w/cli-2d83d388e7" --after "$w/cli-31de168480" --out "$w/testdual25.json"
python3 "$s/check_liveouts.py" "$w/apps-31de168480" "$w/liveouts.json" "$w/band22" "$w/gemm23"
python3 "$s/check_numeric_symbol.py" "$w/apps-3a6b83725a/large/gemver" \
  mech_compact_closed_v2_updated_products_2 6489bf61c3833d7c1c67b0ec8b3691c6955e05571e50a6633173f64d0dd37847 "$w/reach22.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-2d83d388e7/medium/gemm" \
  mech_compact_f64_products df1094f5ac5e97049b4814a54eb9c72f0d3a660ccc35c9a39014e87395deb338 "$w/reach23.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-4113039aee/extralarge/mvt" \
  mech_compact_borrowed_f64_inputs_v1 65248e936877af942b29ce97b44d5afd43df703ecffa716c20bbfaf6c15aafd1 "$w/reach24.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-31de168480/extralarge/bicg" \
  mech_compact_closed_v2 742fecdd63f3791806557436ea25ec2b25e720faa03d294357642bff91d5cdd0 "$w/reach25.json"
```

Regenerate the published tables from the committed observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/panel-products-scale" \
  --previous "$q/vector-tiles-scale" \
  --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" \
  --previous "$q/generator-storage-scale" \
  --previous "$q/staged-reductions-scale" \
  --previous "$q/connected-storage-scale" \
  --previous "$q/broadcast-rows-scale"
```
