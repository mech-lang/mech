# Checked placement of a terminal matrix

[Matched comparisons](RESULTS.md) · [All sizes](MATRIX.md) · [Build hashes, observations, live-outs and transfer checks](observations.json.gz)

A square left operand preserves the extent of a product's right operand. The compiler uses this fact for fully overwritten terminal matrices produced by the existing structured map and product fusion. Eligibility requires an immediate return, no other visible result, immutable input definitions, and an input layout in which every initialized F64 span can be checked. The same [result tiers](../parameter-result-scale/README.md) serve ordinary products. The host charges both the entry and numerical kernel stack frames before choosing a larger owner.

The raw input packet is still checked. An occupied or overlapping loan retains ordinary allocation. A bounded workspace follows the original source path. The checked reservation arrives with one reference, so a successful publication needs no extra retain. A failed speculative row releases that reference before replay. Arithmetic, finite checks, output visibility and the measured boundaries are unchanged.

The only two changes in the 150-application rebuild were MINI TRMM and SYMM. In both, a separate diagnostic relink verified one 4,800-byte payload now lies inside the invocation's owner storage. That storage grows from 1,072 to 8,240 bytes. This removes one separate allocation and release. The same payload charge was live before inspection and zero on discard in each build.

Each comparison used 36 observations per boundary. Old and new Mech outputs were identical in every comparison. TRMM matched strict C bitwise. SYMM's largest absolute difference was 2.84e-14, and both output streams are archived. The independent tests use two families of interaction matrices with different input names, extents, declarations, orientations and near misses. Sixty variants cover the ordinary computation, signed zero, late infinity, overflow, an invalid loop extent and an invalid input shape. The nonfinite cases exercise rejection of a speculative first row. Checks compare both output bytes and failure origins. Oversized results and unsupported source structures retained their original application hashes.

## Reproduction

Use the [common environment and shell functions](../vector-tiles-scale/README.md).

```bash
build_scale_cli ed6ac4e7c1
build_scale_cli 7f2e642a16
match_scale ed6ac4e7c1 7f2e642a16 trmm join56A 36 --size mini
match_scale ed6ac4e7c1 7f2e642a16 symm join56B 36 --size mini
python3 "$s/check_liveouts.py" "$w/apps-7f2e642a16" "$w/liveouts.json" "$w/join56B"
python3 "$s/test_checked_results.py" --before "$w/cli-ed6ac4e7c1" --after "$w/cli-7f2e642a16" \
  --old-build "$w/apps-ed6ac4e7c1" --new-build "$w/apps-7f2e642a16" --out "$w/transfer56.json"
```

Replay the archived observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/checked-results-scale" \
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
  --previous "$q/parameter-result-scale"
```
