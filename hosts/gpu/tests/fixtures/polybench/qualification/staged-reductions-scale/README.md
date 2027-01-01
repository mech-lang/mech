# Direct writes and ordered reductions in one private phase

[Component results](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Observations, application hashes, decisions and test records](observations.json.gz)

The previous compact compiler required a spare for an entire map unless it proved a row prefix or a fixed grid. This excluded mixed computations whose individual operations already knew how to write into the current private bank. The compiler now makes that decision using the same dependency analysis at planning and emission.

* Each independent writer needs a checked shape, a private home and either a complete overwrite with no destination reads or a same-coordinate read of the old cell.
* A reduction can remain in registers through its last consumer when the source proves a single entry, an ordered lifetime and disjoint destinations. All other writers in the phase still need their own proofs. An active store cannot overwrite a future read.
* Large outputs have to be current initialized banks. A guard miss discards unpublished state and resumes ordinary compact execution on the original inputs. The stack and managed transaction limits remain unchanged. An early development build retained the scratch-size check on private spans. The MEDIUM and LARGE build errors are archived in `initial_compile_failures`. No ratios were assigned to those failures.

For the three changed public builds, normalized columns are written directly to a local vector and only selected cells of the destination column are updated. The active column reductions feed the dependent row stores and residual updates in one private phase. The producer vector of column sums need not be populated and reread per iteration. Every dot still accumulates in source order. For a full traversal of C columns this removes C(C−1)/2 active intermediate stores, including 3,160, 28,680 and 719,400 at the three measured sizes. This counts source cells, not cache traffic. The numerical object and linked application hashes for all 147 other cases were unchanged.

## Transfer and exclusions

The [public CLI tests](../../../../../../../scripts/numeric-scale/test_staged_reductions.py) use pre-existing independent sources. They vary the number, order and heights of the destinations, permit a mutation without a log and a log without a mutation, and exercise a sensor interference filter with no normalization, pivot or triangular writes. Seven variants acquired the reduction plan. Two intentionally different dependencies read a foreign cell or a mismatched reduction index. Both declined. All nine check both public call paths on regular inputs, zero iterations, signed zeros, malformed geometry and overflow. Regular results match the scalar references bit for bit.

These exploratory comparisons used six observations for each smaller size and one for LARGE. Unmeasured complete calls still have no ratio. The full-matrix count is based on unrounded point estimates.

## Reproduction

Use the build and comparison functions from the [vector study](../vector-tiles-scale/README.md).

```bash
build_scale_cli 1cba8046ee gramschmidt
build_scale_cli daf33c9c63
match_scale 1cba8046ee daf33c9c63 gramschmidt changed 6 --size small --size medium
match_scale 1cba8046ee daf33c9c63 gramschmidt changed-large 1 --size large
python3 "$s/test_staged_reductions.py" --before "$w/cli-1cba8046ee" \
  --after "$w/cli-daf33c9c63" --out "$w/reductions.json"
```

To regenerate both tables from archived measurements, run

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/staged-reductions-scale" \
  --previous "$q/vector-tiles-scale" --previous "$q/rectangular-tiles-scale" \
  --previous "$q/aligned-rows-scale" --previous "$q/generator-storage-scale"
```
