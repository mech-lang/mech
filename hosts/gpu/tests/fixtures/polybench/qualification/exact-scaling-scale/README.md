# Exact scaling in private matrix updates

[Five-size matrix](MATRIX.md) · [Matched comparisons](RESULTS.md) · [Raw observations, application hashes, tests and sampled instructions](observations.json.gz)

The small and medium Heat-3D programs crossed below strict Clang C on both boundaries after proving exact products. Carrying the scale through ordered additions improved them further and brought both larger sizes below one. The EXTRALARGE entry is only 0.06% under parity. It has one paired observation, so its direction is uncertain.

The public compact compiler changed four of 150 programs. The other 146 retained identical numerical objects and application hashes, including the MINI Heat-3D executable. The 80 matched comparisons used the historical timing boundaries and independent fresh controls. Every measured Mech output matched the reference C result bit for bit. SMALL and MEDIUM each have nine comparisons per change and boundary. LARGE and EXTRALARGE each have one. These are descriptive ratios. The separate recovery of missing complete calls on other programs is outside this archive.

## What the compiler proves

A public compact build can combine a binary64 multiplication and its consuming addition when the product is exact. The [first implementation](https://github.com/mech-lang/mech/commit/90b0334f5fa2de972258b3c413580b3cced85bf2) derives the bound over the expressions of all admitted writers. It uses the existing proof of a closed phase over fully initialized private matrices. Selectors, spans, ownership checks, source charges and the final result check stay in place. A shape miss still takes the original recovery route. Ordinary source and configuration require no new annotations.

1. On the first reached write the generated code scans every private input. A nonzero input must have magnitude at least 2⁻⁵¹² and below 2⁵¹². Either signed zero is permitted. These are binary64 exponent bounds. The scan and every renewal are timed.
2. All admitted words are integer multiples of 2⁻⁵⁶⁴. Adding or subtracting two such numbers preserves that property after rounding. If the local spacing is finer, the exact sum is representable. Otherwise every representable result is already a multiple.
3. A constant multiplier of magnitude 2ᵏ changes this spacing by k bits. The analysis counts the greatest downward shift over every intermediate of every writer. The shared magnitude analysis independently bounds upward growth, charging additions and giving no credit for scaling down.
4. The smaller of the two budgets bounds the number of writes before the next scan. It prevents exceeding 2¹⁰²³ or requiring a step finer than 2⁻¹⁰⁷⁴. Within that window a binary scale is exact even in the subnormal range. Combining it with one addition leaves exactly the original rounding of that addition. A failed scan selects the original checked arithmetic for the rest of the phase.
5. The compiler declines unproved expressions, varying multipliers, and cases whose private contents or control flow cannot support the proof. A product reduction with a varying multiplier gains no permission to contract.

## Transfer and verification

The first transfer test compares 21 additional programs through the public CLI. All 145 input checks passed. Seven binaries gained fused instructions and fourteen were unchanged. The tests use multiple periodic extents, checked selector misses, a destination dependence, non-power coefficients, nonlinear products, signed zeros, extreme exponents, empty and long runs, and malformed input. Each new entry and complete call is compared to the unmodified compiler. Ordinary finite runs are also compared to a separate cell-by-cell evaluation. For the least positive subnormal x, rounding x/2 before adding x returns x. An unconditional fused operation returns twice x.

Two preflight runs originally failed a selection assertion. The test expected every periodic grid to use the new proof. One had an ordinary checked writer on an alternate branch and therefore could not qualify. Its outputs already agreed. We corrected the expectation to require fixed writers and added an assembly check. The archive retains the preflight outcomes.

## Reached work

Each sampled MEDIUM loop processes eight outputs. Separate sampling of the linked numerical symbol verified the same output digest as the timed launches. No sample instrumentation runs inside the benchmark campaign.

| Emission | SIMD loads | SIMD stores | Floating-point instructions | All instructions | Samples in the two fast loops |
|---|---:|---:|---:|---:|---:|
| Original | 25 | 4 | 52 | 87 | 316 of 378 |
| Exact products | 25 | 4 | 44 | 79 | 264 of 331 |
| Common scale | 25 | 4 | 40 | 75 | 269 of 323 |

The [second implementation](https://github.com/mech-lang/mech/commit/ffc85a4c17b768379ee4f76bd5f1a2ef3fad3ca4) recognizes an addition whose two terms share a positive fractional power of two. It represents each subsequent sum in the same order with that scale pending. It keeps the ordinarily rounded scaled value for other uses. A final addition to an unscaled operand can consume the scale in one instruction.

A positive power-of-two shift preserves the order of representable values and tie parity wherever the result is normal. Near zero the lower bound guarantees that even an exact subnormal sum is a multiple of the minimum quantum. The upper bound already assumes that fractional scales give no reduction in magnitude. That covers the larger unscaled intermediate too. A positive scale also preserves the signs of zero. No other multiplier receives this permission.

A second set of 15 independent applications passed 120 input checks, including cancellation, unequal coefficients, tiny values and long recurrences. Four changed. Eleven retained identical executables. The changed averages now require no multiply-add instructions because all the terms carry one scale. The two weighted examples still need one at the final addition to an unscaled term.

## Reproduction

Start with the [common setup and shell functions](../vector-tiles-scale/README.md) on Apple silicon. The middle compiler can be built just for the measured program. The original and final builds should cover every program.

```bash
build_scale_cli f75976c93a
build_scale_cli 90b0334f5f heat-3d
build_scale_cli ffc85a4c17
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-f75976c93a" --after "$w/cli-90b0334f5f" --scales --out "$w/verifyScales46.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-90b0334f5f" --after "$w/cli-ffc85a4c17" --common-scale --out "$w/common47.json"
match_scale f75976c93a 90b0334f5f heat-3d join46H 9 --size small --size medium
match_scale f75976c93a 90b0334f5f heat-3d join46HL 1 --size large --size extralarge
match_scale 90b0334f5f ffc85a4c17 heat-3d join47H 9 --size small --size medium
match_scale 90b0334f5f ffc85a4c17 heat-3d join47HL 1 --size large --size extralarge
python3 "$s/check_numeric_symbol.py" "$w/apps-f75976c93a/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach40Hold.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-90b0334f5f/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach46H.json" --launches 6 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-ffc85a4c17/medium/heat-3d" \
  mech_compact_numeric_5 65aadcc5f9d1b05b41c9f14bbc4b1c69e987de5e3f4782718c5829e165c5bbe6 "$w/reach47H.json" --launches 6 --interval-us 100
```

From the repository root, replay the archive, verify the application identities and count the sampled loop instructions with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/exact-scaling-scale" \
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
  --previous "$q/product-pressure-scale"
python3 "$s/scale_simd_work.py" "$q/exact-scaling-scale/observations.json.gz"
```
