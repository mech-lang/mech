# Rectangular stencil throughput

[All comparisons](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Build manifests, raw clocks and independent checks](observations.json.gz)

The [previous build](../vector-tiles-scale/README.md) had 122 of 150 compiled entries below one. This build reaches 124. The two additional cases are EXTRALARGE Heat-3D and Jacobi-2D. Both are single observations. The 0.999× Heat-3D entry has virtually no margin. No result here establishes a confidence bound.

## Which work changed

* The first change allows final validation of the returned bank when two alternating writers update the same periodic rectangles. The proof checks the complete geometry, the pitch, the repetition count, the input of each writer and the route through the state machine. Each result must depend on the other bank's same-coordinate input via operations that propagate nonfinite values. A detected failure replays the checked path from the original inputs. The old and new schemes initialize both private banks on this path.
* The MEDIUM periodic stencil previously switched from a finite-magnitude bound to a per-pair exponent mask after the budget expired. The generated loop now has seven vector reads, thirteen ordered arithmetic operations and one store per two cells, without the mask, compare and merge. One terminal validation scans the returned bank.
* The second change packs independent expressions across one long row. Neighboring results can share equal input packs even if the number of pairs has a large prime factor. The MEDIUM five-point stencil loads 17 two-element packs per eight outputs instead of 20. It stores four packs with two paired stores. The cell expression and source order are unchanged.
* The wider plan regressed on a higher-pressure expression. A follow-up moved shifted addresses out of the loop and tried two pairs per tile. A further experiment reused equal loads between two rows. This helped the smaller five-point grid but lost on the medium grid. All comparisons remain in the archive.
* The final compiler uses a horizontal tile when two paired memory instructions per base fit the AArch64 volatile vector register budget, including distinct inputs, results and estimated coefficient pressure. Otherwise it retains the earlier counted column loop. The selector uses no program identity, data values or fixed grid dimensions.

The public build of every size and program matches the corresponding measured executable and numerical object. The four larger Heat-3D builds match the first change. The four larger Jacobi-2D builds match the second change. The remaining 142 binaries and objects match the previous matrix, including all MINI cases. Ratios carry over only for identical applications. The complete-call survey adds two previously deferred comparisons.

Eleven directional difference variants check non-square rows and periodic rectangles, even and odd tails, a dependent old-bank read, a shifted center and overflow. Both public call paths must match the earlier implementation, including malformed-shape rejection and an alternate runtime pitch. Regular finite results also use an independent scalar comparison, including signed zero.

## Reproduction

From the repository root, regenerate the reports with

```bash
export PYTHONDONTWRITEBYTECODE=1
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/rectangular-tiles-scale" --previous "$q/vector-tiles-scale"
```

For new measurements use the environment and functions in the [vector reproduction recipe](../vector-tiles-scale/README.md). The single large observations each include an uncapped warm-up per actor. The following schedule retains the failed experiments.

```bash
for rev in 512fb37375 a9b9ce2038 b263aa64b9 10dee03603; do
  build_scale_cli "$rev" heat-3d jacobi-2d
done
build_scale_cli 4ab6b73803
compare_grids() {
  match_scale "$1" "$2" "$3" "$4" 6 --size small --size medium
}
compare_grids f1637c59d1 512fb37375 heat-3d heat4
match_scale f1637c59d1 512fb37375 heat-3d heat4large 1 --size large
match_scale f1637c59d1 512fb37375 heat-3d heat4xl 1 --size extralarge
compare_grids 512fb37375 a9b9ce2038 heat-3d heat5
compare_grids 512fb37375 a9b9ce2038 jacobi-2d jac5
compare_grids 512fb37375 b263aa64b9 heat-3d heat6
compare_grids a9b9ce2038 b263aa64b9 jacobi-2d jac6
compare_grids 512fb37375 10dee03603 heat-3d heat7
compare_grids a9b9ce2038 10dee03603 jacobi-2d jac7
match_scale 512fb37375 a9b9ce2038 jacobi-2d jac5big 1 --size large --size extralarge
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-f1637c59d1" \
  --after "$w/cli-4ab6b73803" --out "$w/testrect8.json"
```
