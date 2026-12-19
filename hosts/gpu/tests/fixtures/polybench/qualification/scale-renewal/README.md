# Renewing exact binary scaling proofs

[Matrix](MATRIX.md) · [Matched results](RESULTS.md) · [Timings, application identities, independent checks and samples](observations.json.gz)

The [original calculation](../exact-scaling-scale/README.md) bounded the maximum exponent of every intermediate. It conservatively charged that largest temporary increase to the next matrix update. The [new calculation](https://github.com/mech-lang/mech/commit/d679d624f13a2d6b5b45a2281bf637845c75b2bf) retains the full intermediate allowance for the current update and carries only the growth of values stored for future reads. The lower precision bound is unchanged.

For a maximum temporary increase T and maximum stored increase S, the last of N updates may need 512 + (N − 1) S + T exponent bits relative to one. The compiler requires this to stay within 1023. If S is zero the upper bound does not expire. The existing independent precision budget still limits the number of updates. Unknown arithmetic, varying multipliers, incomplete private banks and selector misses retain the previous restrictions.

## Physical work

In all four affected numerical objects the only changed instructions are the two initializations of the proof counter. The values are 85 and 169. The two reached MEDIUM loops still use the same 40 floating-point instructions, 25 vector loads and four stores per eight outputs. They account for 254 of 321 samples in the new function. The original benchmark parameters generate these counts.

| Size | Map writes | Full checks of both banks before | After | Bytes no longer examined by these checks |
|---|---:|---:|---:|---:|
| SMALL | 80 | 1 | 1 | 0 |
| MEDIUM | 200 | 3 | 2 | 1,024,000 |
| LARGE | 1,000 | 12 | 6 | 165,888,000 |
| EXTRALARGE | 2,000 | 24 | 12 | 1,536,000,000 |

Counts follow from the entered range guard and the number of maps. Each check visits both entire private matrices. These are logical bytes loaded by the checks. Cache traffic and bytes transferred from main memory were not measured. The terminal result check remains. The compiler rule has no benchmark, extent or iteration-count keys.

The public transfer tests cover 15 additional programs and 120 input checks. Two directional averages gained a longer proof. The remaining thirteen programs kept the old binaries. They include filters already limited by the precision budget, a nonlinear product, unproved dependencies and an alternate writer. The tests compare both public invocation modes and include signed zero, extreme magnitudes, cancellation, long runs and malformed inputs.

## Expiration during a long call

Four more independent applications run through the [public CLI](../../../../../../../scripts/numeric-scale/test_rectangular_tiles.py) on 145 × 31 and 216 × 38 matrices. All four selected different code from the compiler preceding the scale changes. All 28 checks passed. The checks compare both application boundaries with the old entry and compare the returned cells with an independent scalar calculation.

* One expression halves the first interior cell at every update. After 561 writes its value is 2⁻¹⁰⁷³. On the next write, each of two quarter products rounds to zero. Moving the scale outside the addition after the proof expires would return 2⁻¹⁰⁷⁴ instead.
* Another doubles the cell. At the 514th write, separate half products give 2¹⁰²³. Moving the scale outside the addition would already have overflowed. After two more writes the original expression itself returns positive infinity.

The initial overflow test incorrectly required an error at the latter point. The preceding compiler and both new call paths returned the same infinity successfully. The archive retains that failed assertion and diagnostic. The revised test checks the final infinity and the earlier finite counterexample separately. No PolyBench result uses this exceptional input.

## What the timings establish

Across 40 matched comparisons the two Mech builds returned identical output streams. All 20,752,000 decoded result cells matched strict Clang C bit for bit. Separate entry and complete-call launches each contribute to that count.

The [preceding exact product and common scale changes](../exact-scaling-scale/RESULTS.md) had already brought all five sizes below one on both boundaries. This third change reduces the number of proof renewals. MEDIUM and LARGE improved on both boundaries in the new comparison. EXTRALARGE entry lost 1.0% and its complete call lost 0.5%. SMALL entry lost 3.9% even though neither counter expires during that run. Its complete call was essentially unchanged.

We retain the longer proof because it removes repeated work under a general condition and improved both boundaries on the two middle affected sizes. The evidence does not establish a consistent speedup across all sizes. There were nine paired observations per boundary on SMALL and MEDIUM and only one on each larger size. The earlier EXTRALARGE result and the new control are measurements of the same binary in different sessions. Their difference is not a compiler gain. The MINI object and executable did not change.

The matrix incorporates the [twelve additional complete calls](../completed-calls-scale/RESULTS.md) on their original builds. The compiler changes here touch none of those applications. Historical ratios are reused only if the numerical object and final executable are byte-identical. A ratio below one marks a point estimate, with no confidence claim.

## Reproduction

Use the [common setup and shell functions](../vector-tiles-scale/README.md) on Apple silicon. Run the two matched experiments without other timing jobs. The final two commands sample separate launches.

```bash
build_scale_cli f75976c93a heat-3d
build_scale_cli ffc85a4c17
build_scale_cli d679d624f1
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-ffc85a4c17" --after "$w/cli-d679d624f1" --renewal --out "$w/renew48.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-f75976c93a" --after "$w/cli-d679d624f1" --expiry --out "$w/expiry48.json"
match_scale ffc85a4c17 d679d624f1 heat-3d join48H 9 --size small --size medium
match_scale ffc85a4c17 d679d624f1 heat-3d join48HL 1 --size large --size extralarge
python3 "$s/check_numeric_symbol.py" "$w/apps-ffc85a4c17/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach47H.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-d679d624f1/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach48H.json" --launches 6 --interval-us 100
```

To inspect the changed instructions on these builds, compare the two object disassemblies, omitting the filename and section header. The archived differences and object hashes are in `renewCode48.json` under `extras`.

```bash
for size in small medium large extralarge; do
  for rev in ffc85a4c17 d679d624f1; do
    otool -tv "$w/apps-$rev/$size/heat-3d/app.project/entry.o" | grep '^0' > "$w/$rev-$size.s"
  done
  diff -u "$w/ffc85a4c17-$size.s" "$w/d679d624f1-$size.s" || test "$?" = 1
done
```

From the repository root, replay the controls, verify application identities and summarize the sampled loops with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/scale-renewal" \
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
  --previous "$q/exact-scaling-scale"
python3 "$s/scale_simd_work.py" "$q/scale-renewal/observations.json.gz"
```
