# Keeping dependent rectangle updates in cache

[Matched controls](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Raw observations, executable identities, independent tests and sampled code](observations.json.gz)

The [public compact compiler](https://github.com/mech-lang/mech/commit/27b88f17c855472e6e473a00969736d2ca47fa49) can run a sequence of coupled private maps in bands of rows. Each band finishes all its stages before the next band starts. The aim is to shorten the time between a store and the next read of that value, while preserving each cell's expression, address, rounding and order of dependencies.

## Legality and cost

The existing publication proof requires one writer per private bank, no unrecoverable mutation and no array observation between maps. The compiler follows source tag transitions and both outcomes of unresolved branches. It must establish a fixed order and exclude returns or revisits partway through a sequence. It compares the affine row origin of every read with the origin of the corresponding writer. Both streams must advance one physical row at a time.

For a read at relative row t, let t + d be the corresponding writer's relative row. An earlier writer requires d ≤ 0, so the new value is ready. A later writer requires d ≥ 0, so the old value is still available. Equal ordinals retain their source order. Reads from the destination must be same-cell reads. Independent literal and immutable boundary writes stay at their original sites. An earlier reader of such a later writer disqualifies the schedule.

Each original site still checks shapes, current private bank addresses, captures and selectors. Only admitted groups can delay the interior. The checked order remains available when the initial scan declines. The existing finite budget, terminal validation, logical resource charges, replay from intact inputs and publication contract remain in force.

The initial Apple silicon cost model reserves half a core's nominal share of a 16 MiB, four-core L2. A band's depth is the integer quotient of 2 MiB by the sum of the destination row sizes. The hardware used for this experiment reports 16,777,216 bytes and four performance cores per L2. Working sets that fit already retain their prior code.

## Observed execution

Only LARGE and EXTRALARGE FDTD-2D changed among 150 rebuilt applications. The nominal footprint of the three full banks is 28,800,000 and 124,800,000 bytes respectively. Their bands contain up to 72 and 33 rows, or 2,073,600 and 2,059,200 bytes before neighboring rows. The generated LARGE loop advances by 72 and clamps each stage independently at the final band. This accounting measures the span of the passes. We did not measure hardware cache misses.

Separate execution samples of the timed LARGE binaries located all three vector loops, with 903 of 920 samples there before and 921 of 943 after. For eight cells, each version requests 12, 9 and 17 vector loads in the respective loops, four vector stores per loop and 12, 12 and 20 vector arithmetic instructions. All 38,400,000 checked live-out values across both sizes and both boundaries matched strict Clang C bit for bit.

One observation per size and boundary puts EXTRALARGE below C on both paths, improving entry by 12.6% and complete call by 12.9%. LARGE entry lost 1.0% and complete call was essentially unchanged. The earlier LARGE call above C did not recur on the fresh control, so this change gets no credit for that crossing. The estimates carry no confidence claim.

## Independent checks

The [transfer test](../../../../../../../scripts/numeric-scale/test_persistent_maps.py) builds coupled inventory updates with two, three and four banks. Four applications selected bands. Four retained the previous binaries, covering an old-value dependence, a future new-value dependence, a small working set and loss of the persistent-result invariant. All 41 variants matched both public paths against the previous compiler, including zero steps, signed zeros, malformed shapes, a declined magnitude scan and late overflow. A separate scalar recurrence checks successful finite outputs.

## Reproduction

Use the [common Apple silicon setup and shell functions](../vector-tiles-scale/README.md) with the original Mech inputs, public build interface and strict Clang C controls.

```bash
sysctl hw.perflevel0.l2cachesize hw.perflevel0.cpusperl2
build_scale_cli a9d71d0af9
build_scale_cli 27b88f17c8
python3 "$s/test_persistent_maps.py" --bands --before "$w/cli-a9d71d0af9" --after "$w/cli-27b88f17c8" --out "$w/transfer51.json"
match_scale a9d71d0af9 27b88f17c8 fdtd-2d join51FL 1 --size large --size extralarge
for rev in a9d71d0af9 27b88f17c8; do
  python3 "$s/check_numeric_symbol.py" "$w/apps-$rev/large/fdtd-2d" \
    mech_compact_numeric_5 3a3dd3150c752462dd508517fc3c7da959e91f2468d54143348888e393b5e2d0 "$w/reach-$rev.json"
done
```

Replay the archived measurements and inspect the separately sampled code from the repository root.

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/banded-rows-scale" \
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
  --previous "$q/shifted-streams-scale"
python3 "$s/scale_simd_work.py" "$q/banded-rows-scale/observations.json.gz"
```
