# Bounded code generation for exact rectangular fills

[Five-size comparison](RESULTS.md) · [Raw measurements, executable identities and diagnostics](observations.json.gz) · [Earlier row experiment](../selected-rows-scale/README.md) · [Original survey](../full-scale/RATIOS.md)

## Why the row optimization left an EXTRALARGE gap

After the first change, ADI measured 1.256× C at compiled entry and 1.284× C for a complete call on the EXTRALARGE grid. To locate the remaining work we reused that public executable with a shorter run of 16 steps. Out of 2,075 samples directly in generated code, 1,591 landed in two boundary-building loops. Another 85 samples had a return address in the numerical entry and a program counter in memmove. The [first experiment](../selected-rows-scale/README.md) records the instruction ranges and the original profile.

Each direction builds a matrix that retains its input except for constant values on parts of the first and last row. The original literal optimization proved these regions, then abandoned the entire fast path if more than 64 cells needed replacement. This kept generated code small by falling back to a scalar visit to every cell. On a 2,000 × 2,000 grid this meant 4,000,000 coordinate reconstructions and predicate checks to replace 3,996 values, twice per step.

The [compiler change](../../../../../src/native_artifact/program/compact/rectangular_literals.rs) keeps the existing proof. The complement must be an exact same-cell read and every changed region must yield a fixed literal with no data reads. Current shape, capacity, allocation and checked failure handling remain in the caller. Small patches keep direct stores where the displacement fits. Larger regions share the existing uniform fill emitter. Partial-width rectangles advance a row at a time. Whole rows can be joined into one span.

The new path still copies the input once per boundary construction. This is different from the full copy on *every interior row* that the first change removed. In a full MEDIUM invocation, the trace records 79,200 row copies of 1,600 bytes each and 200 boundary copies of 320,000 bytes each. Each boundary then needs only 396 literal stores in place of 40,000 predicate evaluations. Total copy volume increased relative to row staging alone, while the measured runtime fell.

On the shorter EXTRALARGE follow-up, the two new sampled memmove return offsets are 22208 and 47868. The corresponding disassembly has eight packed stores per 128-byte iteration, then a fixed remainder. The short run and the timed applications use the identical Mech executable. Only the runtime step count differs. Both short profiles produce the same full input and output digests and match C in every cell. The shorter runs and all copy traces are excluded from timing.

The independent checks cover a strided rectangle, full-width rows, a single column, an odd-width partial row, and a computed expression that must retain its original code. The checker compares signed-zero bits, every cell and actual copy calls against the general rule. The source programs supplied to the benchmark compiler are unchanged.

## Measurement and replay

The existing 16 KiB row scratch budget fits up to 2,048 F64 columns. Wider rows retain the checked allocation path. The 2,049-column transfer test exercises this limit. The constant-fill optimization has no such row-width restriction.

The table uses fresh matched observations. Every group includes a fresh strict C measurement. MINI through MEDIUM rotate the original build, row staging, strict C and both changes through four positions. LARGE compares row staging to both changes. EXTRALARGE compares the final compiler with C only. Within an iteration, complete-call order reverses entry order. Every result hash must match across builds, iterations and boundaries. There are no repeated attempts to reach a target or statistical claims.

From the root of the checkout, run the following to verify the archived results.

```bash
export PYTHONDONTWRITEBYTECODE=1
s=scripts/numeric-scale
d=hosts/gpu/tests/fixtures/polybench/qualification/literal-runs-scale
python3 "$s/patch_report.py" --out "$d"
```

To collect new observations, use the [first experiment's build instructions](../selected-rows-scale/README.md) through the original and row-staging builds, retaining the same shell variables and build folders. Run the following with a fresh output directory. The large cases include an uncapped warm-up per actor.

```bash
rev=5db31300da1c6c09984cf7c4a58fdc979d9a6718
git worktree add --detach "$w/patch-src" "$rev"
(
  cd "$w/patch-src"
  cargo build -j 4 --release -p mech --features cranelift_build --bin mech \
    --config profile.release.package.mech-gpu.opt-level=0 --config profile.release.package.mech.opt-level=0
  cp "$w/tools/release/mech" "$w/patch-cli"
)
build_adi patch row-v2 --size mini --size small --size medium --size large --size extralarge
compare_patches() {
  python3 "$s/patch_compare.py" --name adi --revision "$rev" \
    --original "$w/before" --rows "$w/row-v1" --patches "$w/row-v2" \
    --verifier "$w/verifier" --out "$w/patch-$1" "${@:2}"
}
compare_patches initial --size mini --size small --size medium --size large
compare_patches xl --size extralarge
python3 "$s/test_literal_runs.py" --before "$w/after-cli" --after "$w/patch-cli" --out "$w/literal-tests.json"
python3 "$s/row_pc.py" --folder "$w/row-v2/extralarge/adi" --suite "$SUITE" \
  --verifier "$w/verifier" --out "$w/patch-pc.json"
python3 "$s/patch_report.py" --work "$w" --out "$w/patch-report"
```

To run the integration tests for all 30 MINI programs and the compact workspace, use the revision containing both compiler changes.

```bash
cargo test -j 4 --release -p mech-gpu --features canonical-native-program,jit \
  --config profile.release.package.mech-gpu.opt-level=0 \
  --test canonical_artifact_polybench --test compact_workspace -- --test-threads=3
```

## Regression controls

The 30 MINI integration tests and three compact workspace tests passed. Rebuilding all 150 applications with the final compiler reproduced 146 archived numerical objects and executables byte for byte. Only ADI at SMALL, MEDIUM, LARGE and EXTRALARGE changed. These are the four changed applications timed in this report. The archive compares MINI and SMALL against the earlier public qualification, and the larger sizes against the frozen survey. Historical clocks were not mixed with the new comparisons.

The [identity archive](identities.json.gz) contains the compiler, object and application digests. Both boundary adapters also passed streaming verification for all 30 MINI programs, including rejection of an altered cell, NaN and a truncated result. Their clocks are excluded. Replay the identity comparison from the repository root.

```bash
python3 "$s/patch_identity.py" --archive "$d/identities.json.gz"
```

To rebuild the controls with the same tools and variables as above, use the following commands.

```bash
for size in mini small scale; do
  sizes=()
  if test "$size" != scale; then sizes=(--size "$size"); fi
  python3 "$s/scale_build.py" --suite "$SUITE" --driver "$w/tools/release/examples/polybench_qualification" \
    --cli "$w/patch-cli" --out "$w/final-$size" "${sizes[@]}"
done
python3 "$s/stream_preflight.py" "$w/final-mini" "$w/verifier"
python3 "$s/patch_identity.py" --archive "$w/identities.json.gz" \
  "$w/final-mini" "$w/final-small" "$w/final-scale"
```
