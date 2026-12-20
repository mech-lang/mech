# Result storage from declared matrix dimensions

[Matched ratios](RESULTS.md) · [All five sizes](MATRIX.md) · [Raw evidence](observations.json.gz)

The compact product adapter already supported extra inline storage in the invocation's owner record. The public build linked the 1 KiB default for every product. The compiler now propagates fixed and configured dimensions through product, transpose and broadcast operations using the same extent rules as the storage planner. For an eligible packet the CLI selects the smallest existing 4 or 8 KiB tier that holds the entire result. The reservation and generated call chain must fit within half the configured stack budget. No data is prepared in advance. The runtime still checks the live result length and storage availability, and keeps the original allocation route for a miss.

All 150 numerical objects, Rust host sources, bindings, input programs and C controls were unchanged. Four executables changed. Each avoided one separate payload allocation and its release. A separate relink of the same numerical objects checked the result address against the live owner, the payload charge and its retirement. In all four cases owner storage went from 1,072 to 4,144 bytes and the live charge was unchanged. The charge returned to zero on discard.

| Application | Result bytes | Separate allocation before | Separate allocation after |
|---|---:|---:|---:|
| MINI 2mm | 3,072 | 1 | 0 |
| MINI 3mm | 2,816 | 1 | 0 |
| MINI GEMM | 4,000 | 1 | 0 |
| MEDIUM GESUMMV | 2,000 | 1 | 0 |

Each pair of Mech builds returned identical output bytes. All 3mm and GESUMMV values matched C exactly. The C and Mech evaluation orders differ for 2mm and GEMM. Their largest absolute differences were 1.42e-14 and 7.11e-15 respectively. The archive includes both complete output streams for independent checking. Ten further applications exercised both declarations and configuration, the default, enlarged and oversized cases, a smaller stack budget, signed zero, cancellation, overflow and malformed inputs. All 60 checks passed. Timing uses the uninstrumented public executables and fresh controls. The results are point estimates.

## Reproduction

Use the [common environment and shell functions](../vector-tiles-scale/README.md) with the upstream sources outside this repository.

```bash
build_scale_cli a52752ce9b
build_scale_cli ed6ac4e7c1
match_scale a52752ce9b ed6ac4e7c1 2mm join55A 36 --size mini
match_scale a52752ce9b ed6ac4e7c1 3mm join55B 36 --size mini
match_scale a52752ce9b ed6ac4e7c1 gemm join55C 36 --size mini
match_scale a52752ce9b ed6ac4e7c1 gesummv join55D 18 --size medium
python3 "$s/check_liveouts.py" "$w/apps-ed6ac4e7c1" "$w/liveouts.json" "$w/join55A" "$w/join55C"
python3 "$s/test_result_tiers.py" --before "$w/cli-a52752ce9b" --after "$w/cli-ed6ac4e7c1" \
  --old-build "$w/apps-a52752ce9b" --new-build "$w/apps-ed6ac4e7c1" --out "$w/transfer55.json"
```

Replay the archived observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/parameter-result-scale" \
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
  --previous "$q/invariant-broadcast-scale"
```
