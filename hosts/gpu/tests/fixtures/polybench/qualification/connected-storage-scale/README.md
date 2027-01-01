# Private storage for connected matrix products

[Component results](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Measurements and executable hashes](observations.json.gz)

The compact compiler can consume an updated matrix in its first transposed contraction while the updated cells are still in registers. The source proof follows a single-use chain, checks shapes, ownership and control flow, and keeps the updated matrix available for subsequent products. Public configuration can establish vector width. The ordinary runtime geometry checks remain in place. A single update can qualify when it feeds a contraction directly.

Previously the connected schedule was dropped if the updated matrix and its live columns would exceed the stack limit. The compiler now reserves one registered private allocation for those spans, reusing dead columns in turn. The result has its own owner. Failure to reserve the private span frees the unreferenced output before the original compact operators run. Stack-only kernels and bounded execution keep their existing contracts.

The changed cases avoid a separate traversal of the updated matrix for the first contraction, saving one reload per updated cell. There are 14,400, 160,000, 4,000,000 and 16,000,000 such cells in order of increasing size. Each updated value is still stored once for the later consumer. No product is reassociated. The [four comparisons](RESULTS.md) include a LARGE entry regression with a gain on complete calls. One sample per boundary on the two largest inputs cannot identify its cause.

## Numerical checks

Mech scales each completed dot, whereas the C source applies the factor to each term before addition. The old and new Mech outputs have identical hashes on all 28 matched observations. Both pass the original finite-output test against strict C, with 97, 351, 1,884 and 3,830 differing binary64 encodings respectively. The first analysis required bit identity to C as well and stopped on this pre-existing difference. No timing was discarded or repeated.

The archive includes the actual C and Mech outputs in `liveouts.json` for a second check of every value and dimension. The report verifies both digests against each observation and independently recomputes the same absolute and relative error bounds as [the streaming verifier](../../../../../../../scripts/numeric-scale/check_stream.rs). Each correctness-only replay is stored separately and excluded from timing statistics. The verifier, C source, compiler flags and timed build interface are unchanged.

Five independently generated rectangular programs use one to three signed corrections and one to five products. The sixth returns an intermediate and must stay separate. Checks cover both public call boundaries, signed zeros, positive inputs, overflow, shape mismatches, a separate scalar calculation and eight allocation denials. The first development build missed single-stage products with configured column width and single updates. The final proof accepts both.

## Reproduction

Use the setup and shell functions from [the first comparison](../vector-tiles-scale/README.md) in a fresh working directory.

```bash
build_scale_cli daf33c9c63 gemver
build_scale_cli cd3756093a
match_scale daf33c9c63 cd3756093a gemver first 6 --size small --size medium
match_scale daf33c9c63 cd3756093a gemver next 1 --size large --size extralarge
python3 "$s/test_private_products.py" --before "$w/cli-daf33c9c63" \
  --after "$w/cli-cd3756093a" --out "$w/products.json"
python3 "$s/check_liveouts.py" "$w/apps-cd3756093a" "$w/liveouts.json" "$w/first" "$w/next"
```

To check the archived observations and regenerate both tables, run

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/connected-storage-scale" \
  --previous "$q/vector-tiles-scale" --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" --previous "$q/generator-storage-scale" \
  --previous "$q/staged-reductions-scale"
```
