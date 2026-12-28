# Consume a private matrix one panel at a time

[Full matrix](MATRIX.md) · [Matched comparisons](RESULTS.md) · [Builds, independent checks, raw observations and sampled code](observations.json.gz)

## Legality and cost

The [compiler change](https://github.com/mech-lang/mech/commit/9162e90fd24bd241514e1a7de515aa56111961e7) extends the existing connected product proof. A transposed product finishes a group of columns by traversing the rows in order. A following forward product consumes exactly those columns next. If that product is the last reader of the private matrix, the compiler can recycle the storage occupied by those columns. The proof also requires a closed region, stable admitted inputs, a private destination, matching logical extents and enough available stack for an entire strip. A later reader, an escaping intermediate or an oversized strip keeps the existing storage plan.

The column results remain in registers through their pointwise expressions. The row consumer carries its partial results across panels in its destination. Each sum begins at positive zero and receives products in the original order, with no horizontal reduction or contraction. The last pointwise expression runs once after all columns. The consumer uses the shared SIMD row shuffle and accepts a final single column, odd row and incomplete vector tile. The original validation, signed-factor alternative, resource admission and compact replay remain available.

GEMVER SMALL previously needed 116,160 private bytes for the updated matrix and intermediate column vector. The new code needs 11,520 bytes for one panel and no intermediate heap allocation. Each input row still supplies 120 values. Ten panels of 12 columns reuse the same private storage. The code also emits the already available direct-result interface when the plan requires no private heap. The entry timer still calls the ordinary compiled entry, while the complete public call can use the direct result. Both own all necessary setup within their respective existing timing boundaries.

## Measurements and limits

SMALL improved 31.7% on entry and 42.1% on the complete call. MINI gained 2.1% on entry and lost 8.6% on the complete call. The earlier MINI entry control also measured below C in this paired comparison. Only SMALL crossed from above to below C on both fresh controls. The unchanged strict C applications and all 24 observations per size and boundary appear in the archive.

The independent [calibration tests](../../../../../../../scripts/numeric-scale/test_private_products.py) cover 16 rectangular programs and five input variants apiece. Seven selected panel streaming. The remaining nine retained byte-identical applications. Fifteen reservation denials recovered with the original output and no private payload charge at retry. Three initial test harness problems are preserved in the archive. The first summary omitted the escape field. The next fault probe missed inline output reservations. The revised probe first used an incorrect type for the live-byte counter. All three were corrected before timing. Fault instrumentation is restricted to separate relinks of unchanged numerical objects.

Both sizes reproduced the previous Mech output bitwise. The strict C comparison passed the existing finite-value check, including 30 of 40 MINI cells and 97 of 120 SMALL cells with different binary64 representations. The largest absolute difference was below 1.75 × 10⁻¹⁰. The raw streams are retained.

The program-counter sampler used separate untimed launches of the measured binaries and verified their output digests. Both reached the new producer and row fold. In the MINI inner loop the disassembly still shows a spill and reload at offsets 940 and 1300. This identifies remaining work. It does not establish the cause of the complete-call regression.

## Reproduction

Use the [common setup](../vector-tiles-scale/README.md) and run

```bash
build_scale_cli a7cd8a8568 gemver
build_scale_cli 9162e90fd2
python3 "$s/test_private_products.py" --before "$w/cli-a7cd8a8568" --after "$w/cli-9162e90fd2" --stream --out "$w/testPanel37.json"
match_scale a7cd8a8568 9162e90fd2 gemver stream37 24 --size mini --size small
python3 "$s/check_liveouts.py" "$w/apps-9162e90fd2" "$w/liveouts.json" "$w/stream37"
python3 "$s/check_numeric_symbol.py" "$w/apps-9162e90fd2/small/gemver" \
  mech_compact_closed_v2_updated_products_2 d16b0f64e8b7851f548f214d1ab62441e1a1f938bff0ffebd921ee9fb64f9141 "$w/reach37.json" --launches 256 --interval-us 10
python3 "$s/check_numeric_symbol.py" "$w/apps-9162e90fd2/mini/gemver" \
  mech_compact_closed_v2_updated_products_2 7d802fe062266d512d5cfb67eb948ae319c95407ceb9bcc69b1125a3a544abf7 "$w/reach37mini.json" --launches 256 --interval-us 10
```

Regenerate the reports with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/last-use-panels-scale" \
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
  --previous "$q/ordered-panels-scale"
```
