# Reusing neighboring vectors in a packed row

[Matched comparisons, including the slower experiment](RESULTS.md) · [Five sizes and both boundaries](MATRIX.md) · [Raw measurements, program identities, samples and tests](observations.json.gz)

The [selected compiler](https://github.com/mech-lang/mech/commit/a9d71d0af9dcb620836ab9f08ae36ad021f75d10) derives shifted reads from two adjacent aligned reads already required by the same expression. The three streams must share an immutable source and row, each with unit cell stride. The source proof has to admit both neighboring spans independently. Concatenating the upper lane from the left pack with the lower lane from the right supplies exactly the requested bits. The operation works with either sign of zero. It changes no arithmetic and cannot introduce a load past either end. Partial tiles use their own admitted packs. A final scalar uses its original address.

## Reached code

Separate sampling located both inner loops of the same MEDIUM applications used for the matched timings. The table counts one continuing iteration of either loop, covering eight result cells. A paired load transfers two vectors. The diagnostic now distinguishes transferred vectors from memory instructions and handles a conditional exit followed by a register copy and an unconditional backedge.

| Version | Load instructions | Vectors read | Lane extracts | FP operations | Vectors stored | Total instructions | Samples in both loops / symbol |
|---|---:|---:|---:|---:|---:|---:|---:|
| Previous | 9 | 17 | 0 | 20 | 4 | 44 | 356/362 |
| Reuse within a tile | 7 | 13 | 4 | 20 | 4 | 44 | 282/288 |
| Also carry between tiles | 6 | 12 | 4 | 20 | 4 | 44 | 371/378 |

The first change removes 64 bytes of vector loads per eight cells. In this MEDIUM case the two inner loops visit 248 rows of 31 groups each per pair of updates. The reduction is 984,064 bytes per pair. These are requested load bytes. The measurement makes no assumption about how many would reach main memory.

SMALL slowed by 1.3% on entry and 1.9% on the complete call. MEDIUM improved 1.4% at both boundaries, narrowly passing one. The one XL pair improved 5.3% on entry and 0.7% on the complete call. The two smaller comparisons use eleven observations per size and boundary. These are exploratory ratios. The larger matrix preserves the SMALL losses and the measured gains. LARGE already peels its first scalar, changing relative stream alignment. Its executable and MINI's are unchanged.

The [second experiment](https://github.com/mech-lang/mech/commit/7714d3bb9a756b8a3399eb7710487e590a780ded) reuses the last pair of each group at the start of the next one. The generated code adds a register move on a second branch and establishes a dependency between successive groups. It slowed all six measured comparisons by 1.7% to 2.6%. The [restoration](https://github.com/mech-lang/mech/commit/6f0e60c4e000a590c263ef2e14a74317fde419df) retains the within-tile change and the extended diagnostic. No time from the second candidate replaces a retained observation.

## Independent checks

The 92 matched observations cover 34,466,400 result values. Each decoded binary64 value matched strict Clang C bit for bit. The two Mech applications in each comparison also returned identical output streams. All three measured objects and executables in the retained change matched the full 150-application rebuild. The other 147 kept their previous object and executable hashes.

Each version ran 75 checks across 15 independently generated applications, including curvature and directional difference expressions in different operand orders. The changed binaries were the six cases with a proved shift. Reads from another row, absent neighbors and old-destination dependencies kept the previous binaries. Tests compare both public call paths with the preceding entry, including invalid shape, alternate pitch, signed zero and zero visits. Successful numerical results also undergo a separate scalar comparison.

## Reproduction

Use the [common setup and shell functions](../vector-tiles-scale/README.md) on Apple silicon. All timings use the original programs, public compact executables and strict Clang C controls. Sample the numerical symbol separately.

```bash
build_scale_cli d679d624f1
build_scale_cli a9d71d0af9
build_scale_cli 7714d3bb9a jacobi-2d
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-d679d624f1" --after "$w/cli-a9d71d0af9" --shifted-streams --out "$w/streams49.json"
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-a9d71d0af9" --after "$w/cli-7714d3bb9a" --shifted-streams --out "$w/streams50.json"
match_scale d679d624f1 a9d71d0af9 jacobi-2d join49J 11 --size small --size medium
match_scale d679d624f1 a9d71d0af9 jacobi-2d join49JX 1 --size extralarge
match_scale a9d71d0af9 7714d3bb9a jacobi-2d join50J 11 --size small --size medium
match_scale a9d71d0af9 7714d3bb9a jacobi-2d join50JX 1 --size extralarge
python3 "$s/check_numeric_symbol.py" "$w/apps-d679d624f1/medium/jacobi-2d" \
  mech_compact_numeric_5 d2134116c60880821ddbd73a6d6b97deecd5703e5730a9f94e204a1b4402a005 "$w/reach48J.json" --launches 10 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-a9d71d0af9/medium/jacobi-2d" \
  mech_compact_numeric_5 d2134116c60880821ddbd73a6d6b97deecd5703e5730a9f94e204a1b4402a005 "$w/reach49J.json" --launches 10 --interval-us 100
python3 "$s/check_numeric_symbol.py" "$w/apps-7714d3bb9a/medium/jacobi-2d" \
  mech_compact_numeric_5 d2134116c60880821ddbd73a6d6b97deecd5703e5730a9f94e204a1b4402a005 "$w/reach50J.json" --launches 10 --interval-us 100
```

From the repository root, replay the archive and count instructions in the sampled loops with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/shifted-streams-scale" \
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
  --previous "$q/scale-renewal"
python3 "$s/scale_simd_work.py" "$q/shifted-streams-scale/observations.json.gz"
```
