# Ordered product chains under register pressure

[All paired measurements](RESULTS.md) · [Retained matrix](MATRIX.md) · [Raw observations, implementation identities, profiles and correctness checks](observations.json.gz)

The public compact compiler used the same source, dimensions, private storage contract and strict arithmetic throughout. Both experiments used 36 new matched observations per boundary on MINI 2mm. The controls varied across experiments. No new clock replaces the earlier measurement of the retained application.

## Wider groups of independent rows

The [first candidate](https://github.com/mech-lang/mech/commit/151ab4313c96d53e266117558f1952ec8a67eaed) shared a right-hand tile across more independent accumulator rows, subject to the register, stack and instruction budgets. In the linked consumer loop this halved the paired right-hand loads from 864 to 432. The loop grew from 403 to 765 instructions and executed 12 times instead of 24. Private intermediate storage doubled from 288 to 576 bytes. The compiled entry tied and the complete call lost 6.7%. We [restored the narrower group](https://github.com/mech-lang/mech/commit/4814eeee64).

## Constant displacements for cache hints

The [next candidate](https://github.com/mech-lang/mech/commit/e08c0101ff41c085144f26bf52da82267182fd6a) used the checked matrix extents to replace four counted loops by 98 immediate read hints inside the timed entry. It changed neither the requested lines nor their order. The compiled entry lost 2.3% and the complete call was effectively unchanged. We [restored the counted loops](https://github.com/mech-lang/mech/commit/91a5c58d0f45ff7c4ced657e39ccda146e846740).

The sample profiles use the linked numerical symbol in separate launches. They include 116, 113 and 85 observations in that symbol respectively. These counts establish execution, with limited precision for attribution. Independent transfer checks used 16 programs for the first change and 24 for the second. Eight and eighteen public binaries changed respectively. Each program had six input checks, covering cancellation, signed zero, overflow and invalid dimensions. The measured Mech results matched the control bytes. The archive includes binary64 live-outs for checking the permitted differences from C.

## Reproduction

Use the [common environment and build functions](../vector-tiles-scale/README.md), then run

```bash
build_scale_cli f75976c93a
build_scale_cli 151ab4313c 2mm
build_scale_cli e08c0101ff 2mm
python3 "$s/test_connected_rows.py" --before "$w/cli-f75976c93a" --after "$w/cli-151ab4313c" --out "$w/testHeight44.json"
python3 "$s/test_connected_rows.py" --before "$w/cli-f75976c93a" --after "$w/cli-e08c0101ff" --hints --out "$w/testHints45.json"
match_scale f75976c93a 151ab4313c 2mm height44 36 --size mini
match_scale f75976c93a e08c0101ff 2mm immediates45 36 --size mini
python3 "$s/check_numeric_symbol.py" "$w/apps-f75976c93a/mini/2mm" \
  mech_compact_borrowed_f64_packet_v1 31285723a6705d4f0a79199fca6a79a5b59e2ed666497ae96c6ba669b9c0c0d5 "$w/reach33A.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-151ab4313c/mini/2mm" \
  mech_compact_borrowed_f64_packet_v1 31285723a6705d4f0a79199fca6a79a5b59e2ed666497ae96c6ba669b9c0c0d5 "$w/reach44.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-e08c0101ff/mini/2mm" \
  mech_compact_borrowed_f64_packet_v1 31285723a6705d4f0a79199fca6a79a5b59e2ed666497ae96c6ba669b9c0c0d5 "$w/reach45.json" --launches 256 --interval-us 10
```

Replay the archived paired observations and verify the retained identities from the repository root with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/product-pressure-scale" \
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
  --previous "$q/neighbor-loads-scale"
```
