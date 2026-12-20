# Paired reads in the ordered panel consumer

[Matched comparisons](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Profiles, paired measurements, identities, live-outs and tests](observations.json.gz)

## Earlier attempt

The [first change](https://github.com/mech-lang/mech/commit/1f46227e5d84f1e4c479dd230e535edd7cbfd614) applied the output expression at the last store of a separately emitted remainder. The final row pass disappeared, but one more register pair had to be preserved. In the MINI profile the former final loop at offsets 1,740–1,800 was gone, and the dependent multiply and add were in the row fold. The instruction change alone does not explain timing. The candidate lost 4.7% at entry and 2.3% on the complete call, with the same direction in both launch orders. The compiler [restored the separate pass](https://github.com/mech-lang/mech/commit/e96b7a51fd671b20e8e8c076adec2370b11d9ea1).

## Adopted change

The next comparison changed the inner row fold. Each private strip is contiguous within a row. Two adjacent pairs of columns can use one paired vector load. For each row, multiplication and addition still take place in the original order. A last single vector or scalar stays in bounds. The register sums never combine different terms of the same dot.

The sampled MINI executable went from 108 instructions per full four-row group at offsets 888–1,316 to 96 at 892–1,272. The 24 strip loads became 12 load-pair instructions. The other two loads, 24 ordered additions, 24 multiplies, 24 lane operations and two stores were preserved. Thirty such groups eliminate 360 reached instructions before the tail. The byte count read is unchanged. Both symbols were sampled separately from the clocks and returned identical results.

There were 48 matched observations per boundary in each comparison. MINI improved on both, with the complete-call ratio just under one before rounding. It displays as 1.000× and is effectively tied. SMALL entry regressed 1.9% and complete call improved 1.7%. This is exploratory evidence only. All other 148 builds retained identical object and application hashes. Both changes passed 80 checks apiece on 16 separate calibration programs, including odd dimensions, opposite signs, escape, multiple consumers and allocation denial. The archive retains the nonidentical C and Mech outputs for both sizes. The Mech versions agreed bitwise.

## Reproduction

Use the [common environment and shell functions](../vector-tiles-scale/README.md).

```bash
build_scale_cli 6cde09bb2b
build_scale_cli 1f46227e5d gemver
build_scale_cli c9c3bab1e5
match_scale 6cde09bb2b 1f46227e5d gemver join58A 48 --size mini
match_scale 6cde09bb2b c9c3bab1e5 gemver join59A 48 --size mini --size small
python3 "$s/test_private_products.py" --before "$w/cli-6cde09bb2b" --after "$w/cli-1f46227e5d" --finish-strip --out "$w/testPanel58.json"
python3 "$s/test_private_products.py" --before "$w/cli-6cde09bb2b" --after "$w/cli-c9c3bab1e5" --load-pairs --out "$w/testPanel59.json"
python3 "$s/check_liveouts.py" "$w/apps-1f46227e5d" "$w/liveouts58.json" "$w/join58A"
python3 "$s/check_liveouts.py" "$w/apps-c9c3bab1e5" "$w/liveouts59.json" "$w/join59A"
for rev in 6cde09bb2b 1f46227e5d c9c3bab1e5; do
  python3 "$s/check_numeric_symbol.py" "$w/apps-$rev/mini/gemver" mech_compact_closed_v2_updated_products_2 \
    7d802fe062266d512d5cfb67eb948ae319c95407ceb9bcc69b1125a3a544abf7 "$w/reach-$rev.json" --launches 384 --interval-us 10
done
```

Replay the archived observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/panel-loads-scale" \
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
  --previous "$q/product-pressure-scale" \
  --previous "$q/completed-calls-scale" \
  --previous "$q/exact-scaling-scale" \
  --previous "$q/scale-renewal" \
  --previous "$q/shifted-streams-scale" \
  --previous "$q/banded-rows-scale" \
  --previous "$q/direct-seeds-scale" \
  --previous "$q/invariant-broadcast-scale" \
  --previous "$q/parameter-result-scale" \
  --previous "$q/checked-results-scale" \
  --previous "$q/phase-results-scale"
```
