# Alternating layer experiment

[All measurements](RESULTS.md) · [Candidate](https://github.com/mech-lang/mech/commit/6eb1cc5b68) · [Raw samples and checks](observations.json.gz)

The experiment interleaved producers and consumers at one row or plane of separation. A proof on both index spans established that each replacement would happen after the last possible read of the old layer. It kept both full banks and all arithmetic, shortening the distance between a store and its next read.

SMALL entry improved for both programs, with no corresponding complete-call improvement. MEDIUM and LARGE Jacobi-2D lost at both boundaries. LARGE Heat-3D was close to unchanged. The short reuse distance alone did not improve throughput across sizes. The compiler was restored to the [previous build](../rectangular-tiles-scale/README.md). No new clocks were attached to the restored binaries. All eleven independent difference programs matched the previous executable on both paths. An old-bank dependency and a missing center prevented the new schedule.

Reuse the preceding build functions and the complete build of 4ab6b73803. Run the following from the repository root.

```bash
build_scale_cli 6eb1cc5b68 heat-3d jacobi-2d
compare_grids 4ab6b73803 6eb1cc5b68 heat-3d heat9
compare_grids 4ab6b73803 6eb1cc5b68 jacobi-2d jac9
python3 "$s/test_rectangular_tiles.py" --before "$w/cli-4ab6b73803" \
  --after "$w/cli-6eb1cc5b68" --out "$w/testrect9.json"
match_scale 4ab6b73803 6eb1cc5b68 jacobi-2d jac9large 1 --size large
match_scale 4ab6b73803 6eb1cc5b68 heat-3d heat9large 1 --size large
```

For verification using only the archived observations, run

```bash
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/layer-schedule-scale" \
  --previous "$q/vector-tiles-scale" --previous "$q/rectangular-tiles-scale"
```
