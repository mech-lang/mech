# Aligning a packed row without a partial SIMD tile

[Matched comparisons](RESULTS.md) · [All sizes](MATRIX.md) · [Raw observations and application identities](observations.json.gz)

The long-row emitter can compute the first cell separately when the destination and most contiguous streams begin half a pack from a row origin. The relative alignment holds across rows only when the pitch is even. All accesses still allow unaligned input addresses. Endpoint proofs cover both scalar cells and the entire vectorized middle.

The unrestricted change regressed on MEDIUM Jacobi-2D and both smaller Heat-3D grids. On a row with 248 interior cells, peeling requires the loop to finish 246 middle cells with an additional three-pair remainder. On the LARGE grid, 1,298 interior cells become 1,296 middle cells plus two scalar endpoints. The middle is now 162 complete eight-cell tiles. The final rule requires the old packed remainder to disappear. Every source cell is still evaluated exactly once.

Of 150 public builds, 149 retained their previous object and executable digests. Only LARGE Jacobi-2D changed. Its object and linked program match the measured candidate byte for byte. Compiled entry and complete call are both below one in a single paired comparison. This is an exploratory result. The [earlier interleaving experiment](../layer-schedule-scale/README.md) remains separate.

The eleven independent difference programs exercise aligned and shifted starts, odd and even line lengths and a disallowed dependency. In particular, 42 interior cells leave a 40-cell packed middle after peeling. All successful finite cases match the scalar check. Both public paths retain the prior behavior on signed zeros, overflow, empty execution, shape rejection and a different runtime stride.

## Reproduction

Use the build and measurement functions in the [previous retained comparison](../rectangular-tiles-scale/README.md).

```bash
build_scale_cli 6c19c73760 jacobi-2d heat-3d
compare_grids 4ab6b73803 6c19c73760 heat-3d heat10
compare_grids 4ab6b73803 6c19c73760 jacobi-2d jac10
match_scale 4ab6b73803 6c19c73760 jacobi-2d jac10large 1 --size large
build_scale_cli a4bf359e27
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-4ab6b73803" \
  --after "$w/cli-a4bf359e27" --out "$w/testrect11.json"
```

Regenerate the tables from the archived observations with

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/aligned-rows-scale" \
  --previous "$q/vector-tiles-scale" --previous "$q/rectangular-tiles-scale"
```
