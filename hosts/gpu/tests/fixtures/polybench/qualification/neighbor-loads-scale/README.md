# Affine row loops and overlapping SIMD loads

[Full five-size matrix](MATRIX.md) · [All matched measurements](RESULTS.md) · [Build identities, output hashes, profiles and observations](observations.json.gz)

We evaluated the ordinary public compact compiler with the original programs and inputs. Runtime shapes, source charges, scalar fallback checks inside the compact executable and floating-point operation order stay unchanged. The compiler uses affine read spans, dependencies and a bounded code budget. Test programs and scripts use named cases only to select measurements.

## Sequential groups

The [first change](https://github.com/mech-lang/mech/commit/7533fdb08c245746e5a92d9bcfc07013e3dc4a57) allows an incomplete group after a counted loop even when the window reads its own destination. A store to one pair still precedes every read from the destination in the next pair. The compiler includes the estimated cost of the tail in its expansion budget. In two MEDIUM FDTD-2D loops 119 loop tests per row became 29, followed by three straight-line pairs and one scalar. The 12 arithmetic operations per eight cells in the first of those loops and 20 in the second are unchanged. All 14 independent comparison programs and their five input variants passed. Ten used different executables. Two programs with only full groups and two with cross-cell dependencies retained their originals.

This reduced loop overhead without a consistent execution gain. EXTRALARGE entry improved 1.9% while the complete call lost 1.1%. SMALL and LARGE regressed at both boundaries.

## Paired transfers

The [second change](https://github.com/mech-lang/mech/commit/84361c099d437df202a44bda697e180de01230bf) loaded two consecutive packs of an immutable stream with one instruction. Both had to be required within the same proved tile. The independent same-cell and overlapping-window tests compared 20 programs with five inputs each. The changed MEDIUM Heat-3D loop used 12 paired loads and one single load per eight cells, replacing 25 singles. Explicit integer adds rose from four to ten. This removed six instructions but transferred the same bytes. Both smaller affected Heat-3D sizes lost at both boundaries. LARGE improved in one paired observation. FDTD-2D remained above C on MEDIUM and EXTRALARGE entry. We [removed the change](https://github.com/mech-lang/mech/commit/8a3dac71c7) before testing lane reuse.

## Reuse of overlapping reads

If two required vectors abut, the last lane of one and the first lane of the next form a third vector. The compiler now reconstructs that third vector from the two existing registers. It requires the same immutable matrix and affine row, two exact adjacent byte offsets, a contiguous read and a fresh span proof for each tail. It never widens a load, uses padding, reads a neighbor from the destination or changes the floating-point tree.

The [initial implementation](https://github.com/mech-lang/mech/commit/df68256cd984382bc3b4cb421ea5c619cd59a94d) reduced memory traffic but introduced extra address adjustments. The [revision](https://github.com/mech-lang/mech/commit/3b7d5a3a47b4ce506a031aaee743fc6a7c6ad441) reuses a stream address already needed by the source. All counts below cover eight output cells per reached MEDIUM loop, including the backedge. The two rightmost columns show work in that revision. The initial controls use sequential groups. Separate sampling reproduced each measured output digest.

| Window | Loads before → after | Total instructions before → initial → revised | FP operations | New lane extracts |
|---|---:|---:|---:|---:|
| FDTD-2D vertical difference | 12 → 12 | 34 → 34 → 34 | 12 | 0 |
| FDTD-2D horizontal difference | 12 → 9 | 34 → 39 → 34 | 12 | 3 |
| FDTD-2D combined difference | 20 → 17 | 50 → 55 → 50 | 20 | 3 |
| Heat-3D interior | 25 → 21 | 87 → 93 → 87 | 52 | 4 |

Both versions improved MEDIUM FDTD-2D at both boundaries in nine paired comparisons each against the same control build. Both regressed on MEDIUM Heat-3D. The revised implementation also regressed on MINI and SMALL Heat-3D. We did not extend its unrestricted Heat-3D measurements to the two largest sizes.

## Scheduling rule

The [final compiler](https://github.com/mech-lang/mech/commit/f75976c93a3f5c57d2622441a4b8453f97471a88) counts source arithmetic operations and prospective lane extractions across each group. It keeps direct loads when that total would exceed the previous count of vector loads and stores. This is a profitability heuristic, separate from the safety proof. For example, the horizontal difference has 12 arithmetic instructions and three new shuffles for 16 original memory instructions. The Heat-3D group already has 52 arithmetic instructions for 29 memory instructions. The model uses the actual group width and source operations. It has no rules for particular dimensions, algorithms or input values.

The original join and the address revision were each compared on 24 additional programs. The final rule has a separate set of 24 applications. These use alternative extents, both planar and periodic layouts, light and arithmetic-heavy expressions, same-cell destination reads and a forbidden cross-cell dependence. Eight changed and sixteen kept their earlier executables. Each has five input checks, including signed zeros and invalid shapes. The test compares both new invocation paths with the original entry and checks ordinary finite outputs independently. All 262 timed comparisons, including the diagnostic below, matched the previous Mech output bytes and every decoded binary64 C value.

The final rebuild keeps all five Heat-3D and all five Jacobi-2D executables unchanged from the [previous matrix](../panel-placement-scale/MATRIX.md). Four FDTD-2D applications have the exact object and application digests of the measured address revision. This retains the MEDIUM entry and complete-call crossings. SMALL improved on both boundaries. Both larger sizes have one primary sample per boundary. EXTRALARGE remains slower than C.

## LARGE complete-call variation

The primary LARGE FDTD-2D observation improved entry by 7.2% and regressed on the complete call by 21.4%. To check the reversal, we fixed six additional comparisons at both boundaries on the same binaries with alternating order. The separate median ratios improved from 0.903× to 0.857× on entry (+5.4%) and from 0.911× to 0.871× on complete call (+4.5%). One of those six new complete-call observations was 1.112× and one new entry observation was 1.028×. We have no identified cause for those excursions. The primary 1.125× complete call stays in the matrix. All counts are descriptive, with no confidence claim.

## Reproduction

Use the [common setup and shell functions](../vector-tiles-scale/README.md) on Apple silicon. Run the following from the repository root. The six additional observations under `cost42FL` are diagnostic only.

```bash
build_scale_cli ca9bca804a fdtd-2d heat-3d jacobi-2d
build_scale_cli 7533fdb08c fdtd-2d heat-3d jacobi-2d
build_scale_cli 84361c099d fdtd-2d heat-3d jacobi-2d
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-ca9bca804a" --after "$w/cli-7533fdb08c" --sequential --out "$w/testSequenced39.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-7533fdb08c" --after "$w/cli-84361c099d" --same-cell --out "$w/testPairLocal40.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-7533fdb08c" --after "$w/cli-84361c099d" --overlap --out "$w/testPairOverlap40.json"
build_scale_cli df68256cd9 fdtd-2d heat-3d
build_scale_cli 3b7d5a3a47 fdtd-2d heat-3d
build_scale_cli f75976c93a
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-7533fdb08c" --after "$w/cli-df68256cd9" --joined --out "$w/testJoins41.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-7533fdb08c" --after "$w/cli-3b7d5a3a47" --joined --out "$w/testJoins42.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-7533fdb08c" --after "$w/cli-f75976c93a" --balance --out "$w/testBalance43.json"
match_scale ca9bca804a 7533fdb08c fdtd-2d affine39 9 --size small --size medium
match_scale ca9bca804a 7533fdb08c fdtd-2d affine39L 1 --size large --size extralarge
match_scale 7533fdb08c 84361c099d fdtd-2d loads40F 9 --size small --size medium
match_scale ca9bca804a 84361c099d heat-3d loads40H 9 --size mini --size medium
match_scale 7533fdb08c 84361c099d fdtd-2d loads40FL 1 --size large --size extralarge
match_scale ca9bca804a 84361c099d heat-3d loads40HL 1 --size large --size extralarge
match_scale 7533fdb08c df68256cd9 fdtd-2d join41F 9 --size medium
match_scale ca9bca804a df68256cd9 heat-3d join41H 9 --size medium
match_scale 7533fdb08c 3b7d5a3a47 fdtd-2d join42F 9 --size small --size medium
match_scale ca9bca804a 3b7d5a3a47 heat-3d join42H 9 --size mini --size small --size medium
match_scale 7533fdb08c 3b7d5a3a47 fdtd-2d join42FL 1 --size large --size extralarge
match_scale 7533fdb08c 3b7d5a3a47 fdtd-2d cost42FL 6 --size large
python3 "$s/check_numeric_symbol.py" "$w/apps-7533fdb08c/medium/fdtd-2d" \
  mech_compact_numeric_5 5317ac436d9b33e4c7fb92f8195ba0a2dc6cbba7175d4d5a2e1d0796c4884996 "$w/reach39.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-84361c099d/medium/fdtd-2d" \
  mech_compact_numeric_5 5317ac436d9b33e4c7fb92f8195ba0a2dc6cbba7175d4d5a2e1d0796c4884996 "$w/reach40F.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-84361c099d/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach40H.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-ca9bca804a/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach40Hold.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-ca9bca804a/medium/fdtd-2d" \
  mech_compact_numeric_5 5317ac436d9b33e4c7fb92f8195ba0a2dc6cbba7175d4d5a2e1d0796c4884996 "$w/reach39old.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-df68256cd9/medium/fdtd-2d" \
  mech_compact_numeric_5 5317ac436d9b33e4c7fb92f8195ba0a2dc6cbba7175d4d5a2e1d0796c4884996 "$w/reach41F.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-df68256cd9/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach41H.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-3b7d5a3a47/medium/fdtd-2d" \
  mech_compact_numeric_5 5317ac436d9b33e4c7fb92f8195ba0a2dc6cbba7175d4d5a2e1d0796c4884996 "$w/reach42F.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-3b7d5a3a47/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach42H.json" --launches 6 --interval-us 100
```

Regenerate the matrix, verify the public executable identities and replay the separate diagnostic with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/neighbor-loads-scale" \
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
  --previous "$q/panel-placement-scale"
PYTHONPATH="$s" python3 - "$q/neighbor-loads-scale/observations.json.gz" <<'PY'
import sys
from pathlib import Path
from scale_progress import measure, unpack
data = unpack(Path(sys.argv[1]))
diagnostic = data['extras']['cost42FL.json']
assert diagnostic['plan']['repeats'] == 6
(key, old, new, ratios), = measure(diagnostic)
primary, = [g for g in data['groups']
            if g['plan']['revisions'] == diagnostic['plan']['revisions']
            and key[0] in g['plan']['sizes'] and key[1] == g['plan']['name']]
for actor, row in [('before', old), ('after', new)]:
    assert row in primary['plan']['builds'][actor]['cases']
for lane, (before, after) in ratios.items():
    print(lane, f'{before:.3f}× → {after:.3f}× ({100*(before/after-1):+.1f}%)')
PY
```
