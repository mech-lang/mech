# Simultaneous affine updates with row broadcasts

[Matched results](RESULTS.md) · [Five-size matrix](MATRIX.md) · [All observations, identities and checks](observations.json.gz)

The new proof applies to a complete one-based rectangle with a single unmasked cell expression and one private destination stream. Every destination read must use the current row or one common invariant row. The column must be the current column or an expression independent of that column. Neither the arithmetic expression nor the number of passes determines eligibility.

The emitter loads each row coefficient before its first write, keeps values from both rows of a pair live before either store, and exchanges the shared row's ordinal with the last ordinal. This permutation is its own inverse and has no effect if the shared row is already last. Other rows see that row unchanged. During its own visit, every varying read in the shared row is of the cell about to be overwritten. All other input spans remain disjoint. Bounds checks and nonfinite-result checks still guard the private phase. Replay starts from the original operands before any publication.

This removes the need to rebuild a separate matrix at every transition. The arithmetic still visits every output cell. Below the stack limit the former compiler could alternate banks. Above it the new proof keeps the computation private for its entire lifetime using one working bank. This also removes repeated admission and intermediate result creation on that route.

## Evidence

Eight independent [public builds](../../../../../../../scripts/numeric-scale/test_row_broadcast.py) reached the rule on rectangular inputs with signed offsets, multiplication, copies, moving rows and constant coefficients. Three more programs with incompatible rows or reflected coordinates declined. Each case checks simultaneous updates against a separate scalar evaluation and compares the previous and revised applications at both boundaries. The 88 input variants include odd tails, first and last rows, skipped loops, out-of-range captures, overflow, signed zeros and malformed shapes.

A separate [profile](../../../../../../../scripts/numeric-scale/check_numeric_symbol.py) of the unchanged MEDIUM application collected 154 samples in the generated phase. The paired loop loads two destination vectors and one shared vector at offsets 612, 616 and 620. The stores at offsets 636 and 652 write back through the same two destination registers. The profile preserves the full disassembly of that symbol and checks the output digest against the timed run. No profile clocks enter the tables.

The five changed applications passed bitwise comparisons against both the previous Mech compiler and strict Clang C. All five sizes were below 1× at both boundaries. The MINI complete call regressed from 0.915× to 0.971×. The LARGE and EXTRALARGE comparisons have one observation per boundary and support no confidence claim.

## Reproduction

Start with the setup and shell functions from [the first comparison](../vector-tiles-scale/README.md).

```bash
build_scale_cli cd3756093a floyd-warshall
build_scale_cli 21eb55be17
match_scale cd3756093a 21eb55be17 floyd-warshall smaller 6 --size mini --size small
match_scale cd3756093a 21eb55be17 floyd-warshall middle 2 --size medium
match_scale cd3756093a 21eb55be17 floyd-warshall larger 1 --size large --size extralarge
python3 "$s/test_row_broadcast.py" --before "$w/cli-cd3756093a" \
  --after "$w/cli-21eb55be17" --out "$w/rows.json"
python3 "$s/check_numeric_symbol.py" "$w/apps-21eb55be17/medium/floyd-warshall" \
  mech_compact_numeric_5 76371db724d85974f6e57f0756e2c8985e50f01a97e9c1ab2ed56df9f61b7be4 "$w/profile.json"
```

To regenerate the reports from the archived observations, run

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/broadcast-rows-scale" \
  --previous "$q/vector-tiles-scale" --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" --previous "$q/generator-storage-scale" \
  --previous "$q/staged-reductions-scale" --previous "$q/connected-storage-scale"
```
