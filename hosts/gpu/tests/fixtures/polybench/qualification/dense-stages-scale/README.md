# Dense product stages and private map scheduling

[Five-size results](MATRIX.md) · [Matched comparisons](RESULTS.md) · [Raw data, builds, tests and profiles](observations.json.gz)

## Retaining dimensions across products

The [compiler](https://github.com/mech-lang/mech/commit/84f293f3edc8d6cf7c7d3b8a2968f5acc8c501fb) propagates input shapes through products, including when a particular producer cannot itself use a register tile. The preexisting register budget determines which rows fit together. Each selected stage checks the current cell count, reduction length and width. The ordinary path remains available for other admitted dimensions. Packed intermediate edges keep their own representation.

The 3mm MINI profile reached the dense right producer in the packed body. The private 18 × 22 output with 24 terms previously read 11 right-hand vectors per term for each of 18 rows. Nine pairs of rows now share these values, reducing the fetched vectors from 4,752 to 2,376. Each dot retains its original sum order. The matched entry improved 6.0% and the complete call regressed 3.7%.

## Interleaving private maps

The [trial](https://github.com/mech-lang/mech/commit/344137fc72dd997c58ab371b8e1568a4c3de8644) computes how far the first map must advance before a second map can safely read its output and overwrite its input. It checks both the forward reads of the consumer and backward reads of the producer. The [test programs](../../../../../../../scripts/numeric-scale/test_rectangular_tiles.py) include longer offsets, separate periodic pitches, shifted centers and reads of the old destination. Ten of 14 selected the schedule. All 70 variants matched, including refusals.

Reordering shortened reuse distance without eliminating accesses. The two MEDIUM Jacobi-2D inner loops retained 44 instructions each with nine load instructions and no stack accesses. Instead of two uninterrupted passes, the new outer loop switches streams every row. SMALL improved at both boundaries, but entry regressed 19.0%, 10.4% and 16.7% on MEDIUM through EXTRALARGE. Heat-3D entry changes stayed below 1% in either direction. We [restored](https://github.com/mech-lang/mech/commit/542f86988aa692ad983523f4e48b08953a813f96) the preceding schedule. No measurement from this trial contributes to the final matrix.

## Bounded memory hints

The [next change](https://github.com/mech-lang/mech/commit/c6d5c9c858f309c1dc874bd3cb26125be82c3d67) schedules Apple silicon read hints for the checked inputs of borrowed register-tiled product graphs. The hints run inside both timing boundaries, after shape validation and before result allocation. Each hint targets an admitted element. The combined lookahead is limited to a hardware page. The source, timing driver, cache treatment and control binaries remain unchanged. The compiler introduces no preparation in the caller.

The [independent product tests](../../../../../../../scripts/numeric-scale/test_dense_stages.py) cover eight different product trees and shapes, declared and configured extents, signed zero, exceptional inputs and invalid spans. Six trees admitted one or more fixed stages. Four admitted the later memory hints. All 40 cases per version matched the reference compiler. Regular and signed-zero results also match a scalar implementation with the same association.

MINI 2mm improved 6.2% at entry and 1.8% on complete calls. MINI 3mm entry improved 1.7%, with a 1.4% complete-call loss. The 3mm complete-call comparator was already below C in this comparison. The entry gaps remain. Across 150 builds these two applications changed. All other numerical objects and executables retained their earlier hashes. All Mech outputs matched their controls bitwise. For 2mm, the source expression scales the completed dot and the C loop scales terms. The separate live-out check records the 140 differing encodings among 384 cells with maximum absolute difference 1.43 × 10⁻¹⁴ or less.

The profiles come from separate untimed invocations with the same executable and output digest. For the short kernels, we pooled all program counter hits from 256 launches. Each is a diagnostic observation, independent of the 24 matched timing observations at each boundary. The archive also retains a failed debugger launch and a corrected overflow test input. The large map cases have one timing observation per boundary per build. These results are exploratory.

## Reproduction

Use the [common setup](../vector-tiles-scale/README.md) and run

```bash
build_scale_cli 44761776a2 2mm 3mm jacobi-2d heat-3d
build_scale_cli 84f293f3ed 2mm 3mm
build_scale_cli 344137fc72 jacobi-2d heat-3d
build_scale_cli c6d5c9c858
match_scale 44761776a2 84f293f3ed 3mm stages31 24 --size mini
match_scale 44761776a2 344137fc72 heat-3d bandH32 8 --size small --size medium
match_scale 44761776a2 344137fc72 jacobi-2d bandJ32 8 --size small --size medium
match_scale 44761776a2 344137fc72 heat-3d bandH32L 1 --size large --size extralarge
match_scale 44761776a2 344137fc72 jacobi-2d bandJ32L 1 --size large --size extralarge
match_scale 84f293f3ed c6d5c9c858 2mm hintsA33 24 --size mini
match_scale 84f293f3ed c6d5c9c858 3mm hintsB33 24 --size mini
python3 "$s/test_dense_stages.py" --before "$w/cli-44761776a2" --after "$w/cli-84f293f3ed" --out "$w/teststages31.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-84f293f3ed" --after "$w/cli-344137fc72" --bands --out "$w/testbands32.json"
python3 "$s/test_dense_stages.py" --before "$w/cli-84f293f3ed" --after "$w/cli-c6d5c9c858" --prefetch --out "$w/testhints33.json"
python3 "$s/check_liveouts.py" "$w/apps-c6d5c9c858" "$w/liveouts.json" "$w/hintsA33"
python3 "$s/check_numeric_symbol.py" "$w/apps-44761776a2/mini/3mm" \
  mech_compact_f64_products_packed 69848b9c10fbfc8afe09594f83d0b4051bdb229dfcda15cb87c2b3db2930251c "$w/reach31old.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-84f293f3ed/mini/3mm" \
  mech_compact_f64_products_packed 69848b9c10fbfc8afe09594f83d0b4051bdb229dfcda15cb87c2b3db2930251c "$w/reach31.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-344137fc72/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach32H.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-344137fc72/medium/jacobi-2d" \
  mech_compact_numeric_5 d2134116c60880821ddbd73a6d6b97deecd5703e5730a9f94e204a1b4402a005 "$w/reach32J.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-c6d5c9c858/mini/2mm" \
  mech_compact_borrowed_f64_packet_v1 31285723a6705d4f0a79199fca6a79a5b59e2ed666497ae96c6ba669b9c0c0d5 "$w/reach33A.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-c6d5c9c858/mini/3mm" \
  mech_compact_borrowed_f64_packet_v1 69848b9c10fbfc8afe09594f83d0b4051bdb229dfcda15cb87c2b3db2930251c "$w/reach33B.json" --launches 256 --interval-us 10
```

Regenerate these tables with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/dense-stages-scale" \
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
  --previous "$q/ordered-doubling-scale"
```
