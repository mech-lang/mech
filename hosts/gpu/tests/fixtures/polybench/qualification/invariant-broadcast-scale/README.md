# Broadcast a checked cell into a contiguous result window

[Fresh comparisons](RESULTS.md) · [Full matrix](MATRIX.md) · [Measurement plans, executable hashes, profiles and checks](observations.json.gz)

The [compiler change](https://github.com/mech-lang/mech/commit/a52752ce9b1ac1d83473834997dc5361c59029bd) recognizes a pure read whose indices are independent of every coordinate that changes in a fixed output window. One-row windows can start at any column. Multirow windows must cover complete physical rows. The input is distinct from the private destination. A checked source selector supplies one scalar. A single finite check covers every identical copy, including a final odd value. The stores must fit the existing expansion budget and AArch64 displacement range. Other windows retain the standard emitter.

## Execution and qualification

The MINI FDTD-2D numerical entry used to check an invariant index at all four corners and iterate over 15 pairs to fill a boundary row. The new entry checks the index once, loads the same cell, duplicates its bits and performs seven paired stores and one vector store. It writes exactly the original 240 bytes. The before and after disassemblies in the archive show the selector and stores at offsets 900–1,100 and 884–932. Separate sampling verified the numerical functions ran and returned the measured outputs. The individual boundary instructions are too short to estimate their cost from these samples.

There are 36 matched observations per boundary at each changed size. All 1,166,400 result cells matched strict C bit for bit. The final 150-application rebuild changed only MINI and SMALL FDTD-2D. The [previous direct-storage result](../direct-seeds-scale/README.md) remains enabled. Entry and complete-call estimates are now below C at all five sizes for FDTD-2D, Jacobi-2D and Heat-3D. These are exploratory point estimates.

The independent inventory tests cover 18 applications and 90 variants. Twelve changed, including dynamic one-index selectors, two-index reads and an axis fixed by a single-row region. Varying selectors, a span beyond the immediate range and an identity boundary retained the original binaries. Both builds also rejected an out-of-range capture at origin 40 on both call paths. The direct ABI test again checked 1,800 values and 25 refusals.

## Reproduction

Use the [common environment and shell functions](../vector-tiles-scale/README.md).

```bash
build_scale_cli 7e30b50d9a
build_scale_cli a52752ce9b
python3 "$s/test_persistent_maps.py" --broadcast --before "$w/cli-7e30b50d9a" --after "$w/cli-a52752ce9b" --out "$w/transfer54.json"
match_scale 7e30b50d9a a52752ce9b fdtd-2d join54F 36 --size mini --size small
for rev in 7e30b50d9a a52752ce9b; do
  appdir="$w/apps-$rev/mini/fdtd-2d"
  python3 "$s/check_numeric_symbol.py" "$appdir" mech_compact_numeric_5 \
    6f0ec1f1b87fc89df11b53be550c89d7fafc3afbef6db6c4c0747a3a0b98d51b "$w/reach-$rev.json" --launches 240 --interval-us 100
  "$appdir/entry" inputs | awk '/^tmax / { $2 += 1 } { print }' > "$w/invalid.input"
  for lane in entry whole; do
    if "$appdir/app" "$w/invalid.input" "$lane" 0 2>"$w/error"; then exit 1; fi
    grep -F 'native failure 103425 at origin 40' "$w/error"
  done
done
```

The [direct ABI test](../direct-seeds-scale/README.md) uses the same procedure with `a52752ce9b` as the application. Replay the archived matrix and inspect the linked numerical functions from the repository root.

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/invariant-broadcast-scale" \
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
  --previous "$q/direct-seeds-scale"
python3 "$s/scale_simd_work.py" "$q/invariant-broadcast-scale/observations.json.gz"
```
