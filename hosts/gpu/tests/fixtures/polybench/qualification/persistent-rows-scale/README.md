# Reuse across adjacent windows and across private map iterations

[Matched comparisons](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Observations, generated code and independent tests](observations.json.gz)

The three experiments use the same [starting compiler](https://github.com/mech-lang/mech/commit/0cf6eca236717f685fa3336208edcca970c4bef7) as their control. The compiler sees ordinary Mech source and declared dimensions. No suite names or input values enter these decisions.

## Packed old values

Loading the old value of every lane before stores permits paired memory operations when every read from the destination uses the same cell. A dependency on an already updated neighbor prevents that schedule. The independent tests changed eight executables and left two dependent cases unchanged. Five variants per case were checked. The reached FDTD-2D implementation failed to improve consistently. SMALL entry improved 1.8% while its complete call regressed 8.2%. Both MEDIUM and LARGE estimates regressed at both boundaries. We [restored the earlier schedule](https://github.com/mech-lang/mech/commit/74bc6f40f2).

## Shared affine reads

For independent packed windows, identical input addresses within the group allow reuse of a previously loaded vector. Only disjoint immutable input reads qualify. The bounded group still has a tail for incomplete rows. In the MEDIUM Heat-3D interior eight cells require 25 vector loads and one loop backedge, down from 28 and four. Each pair still executes the original 13 arithmetic operations. The [independent tests](../../../../../../../scripts/numeric-scale/test_rectangular_tiles.py) also exercise directional and diagonal accesses. Eight changed and two negative cases retained their expected behavior on five inputs each.

The SMALL and MEDIUM entry estimates improved by 8.8% and 1.2%. Other entry estimates regressed, including an 8.5% loss at EXTRALARGE. These results give no evidence of a general speedup at larger extents. Both large sizes have only one observation per boundary and build.

## Proving that an error persists until publication

A closed group of private maps can defer repeated finiteness checks if an infinite or NaN interior value must leave a nonfinite result in the same cell through every subsequent update. The proof follows the original expression through nonfinite-preserving operations, checks boundary behavior and requires a unique writer per target. All outputs remain private. The initial scan covers captured data. A declined preflight retains the checked path. On exhaustion of the conservative finite budget, qualifying maps run without per-operation masks and a final joint scan guards publication. Failure can replay from intact inputs. Source fees and scalar checks are unchanged.

For MEDIUM FDTD-2D the earlier budget covered 127 of 300 map applications. The new terminal check visits 144,000 cells once instead of continuing masked arithmetic for the remaining applications. All four changed sizes improved at both boundaries. MEDIUM and EXTRALARGE entry remain above C. The [independent programs](../../../../../../../scripts/numeric-scale/test_persistent_maps.py) include two, three and four arrays, amplification, erasure, division and a case within the initial budget. Four selected the change and three retained the prior binary. The 44 variants compare results and exit status, including late overflow. The archive retains two errors in the first drafts of the generated test sources.

The separate uninstrumented profiles in the archive reached the three linked numerical functions and reproduced the respective measured output digests. Samples establish execution only. The final rebuild changed nine object and executable pairs. The other 141 keep their previous observations. All results are descriptive.

## Reproduction

Use the [shared setup](../vector-tiles-scale/README.md) and run

```bash
build_scale_cli 0cf6eca236 fdtd-2d heat-3d
build_scale_cli f7c88aef9f fdtd-2d
build_scale_cli dbf90d529b heat-3d
build_scale_cli 79a6be66d4
match_scale 0cf6eca236 f7c88aef9f fdtd-2d same27 6 --size small --size medium
match_scale 0cf6eca236 f7c88aef9f fdtd-2d same27L 1 --size large --size extralarge
match_scale 0cf6eca236 dbf90d529b heat-3d overlap28 6 --size mini --size small --size medium
match_scale 0cf6eca236 dbf90d529b heat-3d overlap28L 1 --size large --size extralarge
match_scale 0cf6eca236 79a6be66d4 fdtd-2d publish29 6 --size small --size medium
match_scale 0cf6eca236 79a6be66d4 fdtd-2d publish29L 1 --size large --size extralarge
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-0cf6eca236" --after "$w/cli-f7c88aef9f" --same-cell --out "$w/testrect27.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-0cf6eca236" --after "$w/cli-dbf90d529b" --overlap --out "$w/testrect28.json"
python3 "$s/test_persistent_maps.py" --before "$w/cli-0cf6eca236" --after "$w/cli-79a6be66d4" --out "$w/testpublish29.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-f7c88aef9f/medium/fdtd-2d" \
  mech_compact_numeric_5 5317ac436d9b33e4c7fb92f8195ba0a2dc6cbba7175d4d5a2e1d0796c4884996 "$w/reach27.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-dbf90d529b/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach28.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-79a6be66d4/medium/fdtd-2d" \
  mech_compact_numeric_5 5317ac436d9b33e4c7fb92f8195ba0a2dc6cbba7175d4d5a2e1d0796c4884996 "$w/reach29.json"
```

Regenerate the tables and check the recorded identities with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/persistent-rows-scale" \
  --previous "$q/vector-tiles-scale" \
  --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" \
  --previous "$q/generator-storage-scale" \
  --previous "$q/staged-reductions-scale" \
  --previous "$q/connected-storage-scale" \
  --previous "$q/broadcast-rows-scale" \
  --previous "$q/panel-products-scale" \
  --previous "$q/shared-streams-scale"
```
