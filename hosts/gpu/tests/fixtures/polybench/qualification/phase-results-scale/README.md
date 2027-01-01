# Invocation-owned output of a fully initialized recurrence

[Matched comparison](RESULTS.md) · [All sizes](MATRIX.md) · [Observations and transfer checks](observations.json.gz)

The existing prefix proof establishes full overwriting, a checked first write and ordered use of earlier results. The compiler now carries the resulting extent into the same automatic reservation planner used by matrix products. An expanded reservation requires the configured stack budget to cover the entry, the phase kernel and the owner tier with host headroom. For a bounded workspace the entry branches to the original source allocation sequence before any reservation. The shape, first-write, overlap and failure guards remain in place.

Only MEDIUM TRISOLV changed in the 150-application rebuild. The separate placement check showed that the 3,200-byte live result moved into the invocation's 4,144-byte owner storage. This removed a separate heap allocation and release. The logical payload charge and retirement were identical. Both builds emitted identical outputs. The archive includes the Mech and strict C outputs, whose largest difference was 6.93e-13.

The older complete-call observation of 1.140× did not reproduce. In 36 fresh comparisons per boundary the complete-call control was 0.727× and the new build measured 0.689×, a 5.6% speedup. The entry improved from 0.686× to 0.666×, a 3.1% speedup. These are exploratory ratios.

Thirty further checks apply the same placement rule to an independently authored nonlinear energy filter. Its epilogue squares a mixture and scales it by the current coefficient. The checks cover both parities, unchanged small and oversized cases, both expanded tiers, zero trips, partial updates, an unchanged first write, a late infinite sample and a failing loop bound.

## Reproduction

Use the [common environment and shell functions](../vector-tiles-scale/README.md).

```bash
build_scale_cli 7f2e642a16
build_scale_cli 6cde09bb2b
match_scale 7f2e642a16 6cde09bb2b trisolv join57A 36 --size medium
python3 "$s/check_liveouts.py" "$w/apps-6cde09bb2b" "$w/liveouts.json" "$w/join57A"
python3 "$s/test_prefix_placement.py" --before "$w/cli-7f2e642a16" --after "$w/cli-6cde09bb2b" \
  --old-build "$w/apps-7f2e642a16" --new-build "$w/apps-6cde09bb2b" --out "$w/transfer57.json"
```

Replay the archived observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/phase-results-scale" \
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
  --previous "$q/checked-results-scale"
```
