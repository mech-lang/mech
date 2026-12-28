# Bounding the working set of ordered matrix products

[Complete matrix](MATRIX.md) · [Matched results](RESULTS.md) · [Observations, profiles, checks and build identities](observations.json.gz)

All 150 compiled-entry and 150 complete-call point estimates are below one before rounding. Their respective geometric means are 0.509× and 0.487× relative to strict Clang C. The closest complete call, [MINI GEMVER](../panel-loads-scale/README.md), is only 0.027% below one. It rounds to 1.000× and is effectively tied. The closest entry is MEDIUM Jacobi-2D at 0.997×.

This is a rolling exploratory matrix. The public CLI rebuilt all 150 applications. Exactly two generated objects and linked applications changed. Both were measured against a fresh build comparison and strict C at each boundary, with one observation per actor and boundary. The other 148 have identical object and executable hashes to the previous build and retain their earlier observations. This result does not establish simultaneous statistical confidence or transfer to an unseen corpus.

## Compiler change

The [previous emitter](https://github.com/mech-lang/mech/commit/c9c3bab1e5954ff3b4384eb0d2e701c7e6084d10) walked the entire right operand for each four-row output group. The [new emitter](https://github.com/mech-lang/mech/commit/6eb54691e07446bc08b74df5d5eae9ac73a4de4d) can process a contiguous interval of reduction terms across all output rows before advancing to the next interval. This shortens the distance between uses of the same right-hand data across successive row groups.

Selection starts with an existing ordered product and a proved pointwise expression on its result. The operands must be untransposed inputs with compatible declared or configured shapes. The existing panel requires at least one full register tile. Partitioning also needs a subsequent row group to reuse the data. On Apple silicon the cost model reserves 2 MiB, half one core's nominal share of a 16 MiB four-core cache. This is a scheduling estimate. With four rows per tile it budgets four rows each of output and companion data, then one right-hand row and four left values per term. The maximum depth is rounded down to a multiple of eight doubles. If even one such block cannot fit or the whole reduction already fits, the existing schedule remains in use. No application identifier, fixture dimensions or data values enter this calculation.

The public adapter still validates the actual shapes, spans, resource limits and result storage. Scratch is private and the result span must be disjoint from every input. The first interval starts from positive zero without reading the destination. Later intervals restore each binary64 accumulator from its own initialized destination cell. No partial reductions are added together. The original multiply and add order continues across the boundary, and the pointwise expression executes once, after the last term. The same rules apply to leftover rows, vector pairs and scalar tails. No extra allocation, hidden input packing or source edit is required.

## Measured and derived work

| Case | Right operand before | Maximum active right data | Terms per interval | Intervals | Additional accumulator reads and writes |
|---|---:|---:|---:|---:|---:|
| LARGE | 10,560,000 B | 1,971,200 B | 224 | 6 | 88,000,000 B |
| EXTRALARGE | 47,840,000 B | 1,913,600 B | 104 | 25 | 1,766,400,000 B |

These are logical byte counts from the verified schedule. The extra traffic is two eight-byte transfers per output per interval boundary. The number of matrix elements loaded by the dot products is unchanged. No cache miss counters were collected.

Separate program-counter sampling of the exact measured applications found the following hot loops in `mech_compact_f64_products`. Offsets include the conditional backedge. The fractions count samples in that loop among samples in the symbol.

| Case | Before offsets | Before samples | After offsets | After samples |
|---|---|---:|---|---:|
| LARGE | 2,560–2,748 | 553/558 | 3,388–3,576 | 552/557 |
| EXTRALARGE | 2,560–2,748 | 7,430/7,457 | 3,388–3,576 | 1,856/1,894 |

Each full tile still executes 16 two-lane multiplies, 16 two-lane adds, four scalar broadcasts and two paired vector loads per term. Both new applications limit the next interval at offsets 3,340–3,348. The immediate is 224 for LARGE and 104 for EXTRALARGE. Sampling ran separately from timing. Neither the diagnostic samples nor their counts contributed to the ratios.

## Correctness

Both boundaries gave byte-identical outputs across the two Mech revisions. The strict C checks covered all 1,100,000 and 4,600,000 result cells. The existing Mech and C source expressions round differently. Their maximum absolute differences were 7.73e-12 and 2.99e-11 respectively. The [stream verifier](../../../../../../../scripts/numeric-scale/check_stream.rs) requires finite results and bounds the error by the larger of 1e-9 absolute and 1e-10 relative. The input, Mech output and C output hashes reproduce the previously checked survey streams.

Seven independent shapes passed 31 input scenarios at both boundaries. They include configured and declared dimensions, exact and partial intervals, an extra single term, three intervals, odd row and column tails, signed zero, overflow and invalid shapes. Three cancellation cases put the terms `2^54, -2^54, 1` across an interval boundary. The ordered dot yields one, while independent partial sums would yield zero. Three negative schedules check no row reuse, a fitting operand and insufficient columns.

## Reproduction

Use the [common environment and shell functions](../vector-tiles-scale/README.md) through the definition of `match_scale` from a checkout containing this report.

```bash
build_scale_cli c9c3bab1e5
build_scale_cli 6eb54691e0
match_scale c9c3bab1e5 6eb54691e0 gemm join60A 1 --size large --size extralarge
python3 "$s/test_product_panels.py" --before "$w/cli-c9c3bab1e5" \
  --after "$w/cli-6eb54691e0" --term-bands --out "$w/testBand60.json"
for rev in c9c3bab1e5 6eb54691e0; do
  python3 "$s/check_numeric_symbol.py" "$w/apps-$rev/large/gemm" mech_compact_f64_products \
    25bcbfe90a08067ca6447dbd05d400dac9bbab6f5541cd423045ca5c118acf3b "$w/reach-$rev-large.json"
  python3 "$s/check_numeric_symbol.py" "$w/apps-$rev/extralarge/gemm" mech_compact_f64_products \
    7ea02ef80bfe81f743974167238bd5e60dffb6c6659f334e7092bdd67b4c5378 "$w/reach-$rev-xl.json"
done
```

Replay the archived observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/product-bands-scale" \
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
  --previous "$q/invariant-broadcast-scale" \
  --previous "$q/parameter-result-scale" \
  --previous "$q/checked-results-scale" \
  --previous "$q/phase-results-scale" \
  --previous "$q/panel-loads-scale"
```
