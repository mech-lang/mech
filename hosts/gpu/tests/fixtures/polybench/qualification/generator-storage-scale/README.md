# Automatic storage for closed row recurrences

[Measurements](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Observations, identities, independent tests and compiler decisions](observations.json.gz)

The [preceding compiler](../aligned-rows-scale/README.md) already emitted SIMD for pairs of independent rows. Its 64 KiB private stack limit applied to the complete result as well as the frame and row scratch. A larger result lost the entire row schedule. The new placement keeps the frame and captures on the stack. An oversized output receives an unpublished heap owner. If the remaining banks would still exceed the stack budget, they receive a second temporary owner. A successful result occupies its final owner directly. A caller with append-only storage retains source allocation order.

On the largest grid, the conservative managed replay bounds were 19,779,612,188,036,801,152 and 32,961,184,854,521,398,912 work units. Neither fits a 64-bit credit. The compiler now sums the products of visit counts and replay charges in checked 128-bit arithmetic. Managed execution still requires the full reservation to fit in 64 bits. Compact emission can reuse the verified region and private bank layout under its own guards. Missing geometry, invalid banks and incomplete work bounds still decline. No managed admission is issued for the oversized cases.

The largest case uses two groups of 3,840 and 2,160 paired rows respectively. Each invocation of a pair runs the two ordered recurrences on independent lanes. The two generators reserve 60,480 and 107,520 scratch cells and only 1,024 bytes each in their shared local slot. The measured objects report the group counts and scalar tails in the archive. No change to data, formulas, timing boundaries or stack limits was made.

## Failed cleanup check and correction

A single-denial diagnostic at `212e6ccfeb` found 69,992 bytes still registered at the first ordinary allocation after a failed scratch request. Unpublished owners have zero value references. Decrementing a value reference delayed reclamation until heap teardown. The correction uses the private deallocator before replay and on successful scratch retirement. The diagnostic links a copy of the unchanged numerical object. It never supplies timings.

Five independent two-filter programs exercise odd and even row counts, the three storage placements, signed zeros, overflow and invalid geometry. The old and corrected executables agree. Regular and signed cases also match the scalar recurrence bit for bit. Six separate allocation denials all preserve the original result and report zero live bytes at the first subsequent request. The archived failure and earlier timings remain available. Only the final corrected binaries supply changed matrix entries.

## Reproduction

Use the build and comparison functions in the [vector study](../vector-tiles-scale/README.md). Run the following from the repository root. The two smaller comparisons use six observations at each boundary. LARGE and EXTRALARGE use a single comparison per boundary. These are screening results.

```bash
build_scale_cli a4bf359e27 deriche
for rev in 3cb1dcb53e 50118b54aa 212e6ccfeb; do build_scale_cli "$rev" deriche; done
build_scale_cli 1cba8046ee
match_scale a4bf359e27 3cb1dcb53e deriche first 6 --size mini --size small --size medium
match_scale a4bf359e27 3cb1dcb53e deriche first-large 1 --size large
match_scale a4bf359e27 50118b54aa deriche second 6 --size small --size medium
match_scale a4bf359e27 50118b54aa deriche second-large 1 --size large
match_scale 50118b54aa 212e6ccfeb deriche wide 1 --size extralarge
match_scale a4bf359e27 1cba8046ee deriche corrected 6 --size small --size medium
match_scale a4bf359e27 1cba8046ee deriche corrected-big 1 --size large --size extralarge
python3 "$s/test_generator_storage.py" --before "$w/cli-a4bf359e27" \
  --after "$w/cli-1cba8046ee" --out "$w/filters.json"
```

To verify and regenerate the tables from the archived measurements, run

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/generator-storage-scale" \
  --previous "$q/vector-tiles-scale" --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale"
```
