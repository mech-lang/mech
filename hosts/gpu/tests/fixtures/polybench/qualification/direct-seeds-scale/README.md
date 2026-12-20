# Direct compact destinations for copied input groups

[Matched comparisons](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Raw measurements, executable hashes, numerical code and independent tests](observations.json.gz)

The [compiler](https://github.com/mech-lang/mech/commit/7e30b50d9a55402ff23284f990b2b76e09dcd9a7) extends the public compact destination ABI to a private phase that already initializes its complete group of results while scanning the inputs. It verifies that the generated phase has no use of the heap parameter and that its terminal publishes a permutation of the initialized banks. The caller derives the destination from that terminal order. The phase still receives its seed pointers in the original bank order.

A direct call checks destination capacity, alignment, address arithmetic and separation from the input packet, original banks and every other borrowed matrix, including read-only captures. The caller frame and payload must fit the public stack budget. All descriptor binding, seed copying, admission, computation and final publication remain part of the complete call. The destination is private until success. A refusal uses the ordinary checked compact call on the intact loans.

## What changed

In MINI FDTD-2D the ordinary runtime supplies three result spans with independent ownership records over one allocation. The new complete call avoids that reservation and cleanup by using a 14,400-byte compiler-sized destination. The generated direct wrapper reports a 368-byte stack frame. The ordinary compiled entry is still timed with the normal ownership contract. The 5,248-byte linked numerical body has the same SHA-256 in both binaries, `5d6b4a841efc4b9bcc74838ea3e1f8539fd2aa34421170b7c56730a673370e57`. Its location changed. The archive retains both addresses.

The complete call improved 14.0%, from 1.078× to 0.946× C. Entry moved from 1.003× to 1.012×. Keep that 0.9% loss in the matrix. The full rebuild changed only the MINI FDTD-2D application. No confidence claim follows from these exploratory estimates.

An [earlier experiment](https://github.com/mech-lang/mech/commit/fb812d0c29d146e1e55ad9d5113376fdb339f512) carried row vectors through pairs of iterations with a mid-pair exit on an odd last row. Two sampled loops previously executed 18 continuing rows each and then exited on row 19. Each continuing row copied 15 vectors. The replacement executes nine complete pairs and one final row with zero register copies. The two loops dropped from 4,300 instructions to 3,717 per update. Entry lost 1.8%, complete call improved 0.6% and the body grew to 5,888 bytes. We [restored the previous loop](https://github.com/mech-lang/mech/commit/3cc9d61790efb039d13414f7c855862e4a144cc9) before the direct-placement experiment. Each experiment used 36 fresh matched observations per boundary. All 259,200 output comparisons with strict C were bit-exact.

## Independent checks

The row-pair experiment passed 80 checks on 16 directional programs. Six changed. The destination experiment passed 36 checks on seven inventory applications. Four selected direct storage, including a reversed publication order. Three retained the previous executable. The [linked ABI test](../../../../../../../scripts/numeric-scale/check_direct_seeds.rs) verified all 1,800 result cells against the ordinary entry, unchanged inputs and output guards, and 25 refusals including overlap with each loan and with the packet. The first attempt to link the diagnostic under Rust's unit-test mode required repository-only runtime test modules. The standalone driver links the exact public object without them.

## Reproduction

Use the [common environment and shell functions](../vector-tiles-scale/README.md). All public application comparisons use unchanged Mech source and strict Clang C.

```bash
build_scale_cli 27b88f17c8
build_scale_cli fb812d0c29 fdtd-2d
build_scale_cli 7e30b50d9a
python3 "$s/test_rectangular_tiles.py" --carried-rows --before "$w/cli-27b88f17c8" --after "$w/cli-fb812d0c29" --out "$w/transfer52.json"
python3 "$s/test_persistent_maps.py" --caller --before "$w/cli-27b88f17c8" --after "$w/cli-7e30b50d9a" --out "$w/transfer53.json"
match_scale 27b88f17c8 fb812d0c29 fdtd-2d join52FM 36 --size mini
match_scale 27b88f17c8 7e30b50d9a fdtd-2d join53FM 36 --size mini
for rev in 27b88f17c8 fb812d0c29 7e30b50d9a; do
  python3 "$s/check_numeric_symbol.py" "$w/apps-$rev/mini/fdtd-2d" \
    mech_compact_numeric_5 6f0ec1f1b87fc89df11b53be550c89d7fafc3afbef6db6c4c0747a3a0b98d51b "$w/reach-$rev.json" --launches 240 --interval-us 100
done
project="$w/apps-7e30b50d9a/mini/fdtd-2d/app.project"
"$project/../entry" inputs > "$project/check.input"
sed '/^fn main()/,$d' "$project/main.rs" > "$project/seed_checks.rs"
cat "$s/check_direct_seeds.rs" >> "$project/seed_checks.rs"
(cd "$project" && rustc --edition=2024 --cfg 'feature="canonical-native-runtime"' --cfg compact_direct_result -C link-arg=entry.o -O seed_checks.rs -o seed_checks && COMPACT_INPUT=check.input ./seed_checks)
```

Replay from the repository root and check the separately sampled loops.

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/direct-seeds-scale" \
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
  --previous "$q/banded-rows-scale"
python3 "$s/scale_simd_work.py" "$q/direct-seeds-scale/observations.json.gz"
```
