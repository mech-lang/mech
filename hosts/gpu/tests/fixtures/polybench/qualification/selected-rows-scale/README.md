# Scaling single-row updates in the compact compiler

[Follow-up with larger literal regions](../literal-runs-scale/RESULTS.md)

[Matched results](RESULTS.md) · [Raw observations and copy traces](observations.json.gz) · [Earlier size survey](../full-scale/README.md)

## Why the gap widened

Each step in the unchanged [ADI source](../../adi.mec) solves along two directions. Each direction visits the interior rows in forward and reverse order. A comprehension describes the new matrix and returns the old cell everywhere outside one selected row. The C loops update the active line directly.

The previous compiler could already restrict arithmetic to that row. Its storage proof required enough private scratch for the entire matrix. MINI needs 3,200 bytes and fits the existing 16 KiB limit. SMALL needs 28,800 bytes. When the matrix exceeded the limit, each row update allocated a new result and copied the whole old matrix to preserve its unchanged cells.

For side length N and T time steps, the source contains 4T(N−2) row updates. Copying 8N² bytes each introduces O(TN³) copy work on top of O(TN²) arithmetic. At LARGE the implied copy volume is 15.968 TB per call. This is a logical volume, not a DRAM counter or a peak memory measurement. We traced the actual calls on SMALL and MEDIUM.

A 1 ms macOS sample of the original MEDIUM application found 225 of 253 and 177 of 207 numerical samples in memmove across its two invocations. Each return offset in the trace matches one of the four indirect calls in the linked entry. The much shorter C profile had 36 kernel samples. Every C and Mech output cell matched bitwise. An independent single-invocation diagnostic then intercepted memmove and recorded the lengths and numerical callers in the same unmodified binaries. Its clocks were excluded.

## Compiler rule

The changed [selected-row emitter](../../../../../src/native_artifact/program/codegen/numeric_map_dots/cells/selected_row.rs) partitions a row at the possible truth changes of constant column comparisons. It proves an affine input span for each path. Long spans use counted two-lane SIMD operations in the original expression order and a scalar tail. The baseline and candidate share the same unrolling budget.

The [compact collection builder](../../../../../src/native_artifact/program/compact/collections.rs) can reuse a dead identity input when the owner has one reference, exact capacity and compatible geometry. Other inputs must be disjoint. One private row must fit the existing scratch budget. All reads observe the old matrix, including same-row neighbours. The compiler publishes a single row only after validation. Unproved layouts, live or borrowed values, guarded failures and bounded allocation order retain their checked paths. No benchmark identifier, dataset dimension or input value selects the rule.

The transfer check computes a neighbouring-cell blend on non-square grids with an independent scalar reference. It covers even and odd spans, signed zeros, first and last rows, selectors outside the grid, nonfinite replay and shape rejection. It checks that a borrowed bank, a bank used again later, and an over-budget row do not take the staged path. Copy counts are checked independently of the text output.

## Reproduction

Use an Apple silicon Mac, the repository Rust toolchain, Python 3.14 and the same local PolyBench/C 4.2.1-beta checkout described in the [survey instructions](../full-scale/README.md). Set SUITE to its absolute location. From the root of this revision, replay the archived measurements without compiling anything.

```bash
export PYTHONDONTWRITEBYTECODE=1
s=scripts/numeric-scale
d=hosts/gpu/tests/fixtures/polybench/qualification/selected-rows-scale
python3 "$s/row_report.py" --out "$d"
```

For a fresh native comparison, use a new working directory. The qualification driver is used only to discover the order of input names. The standard public compact CLI produces every timed executable. The [same boundaries and control flags](../full-scale/README.md) apply. The script imposes no timing deadline. The original expensive LARGE and EXTRALARGE paths are excluded.

```bash
set -eu
w=$(mktemp -d)
before=d0c20f72e79212a74fe60eca3baed7c38b971f12
after=55070b5a722f22e0a8c3c43a030e87fdfff4cafd
export CARGO_TARGET_DIR="$w/tools"
for actor in before after; do
  if test "$actor" = before; then rev=$before; else rev=$after; fi
  git worktree add --detach "$w/$actor-src" "$rev"
  (
    cd "$w/$actor-src"
    if test "$actor" = before; then
      cargo build -j 4 --release -p mech-gpu --features canonical-native-program,jit \
        --example polybench_qualification --config profile.release.package.mech-gpu.opt-level=0
    fi
    cargo build -j 4 --release -p mech --features cranelift_build --bin mech \
      --config profile.release.package.mech-gpu.opt-level=0 --config profile.release.package.mech.opt-level=0
    cp "$w/tools/release/mech" "$w/$actor-cli"
  )
done
rustc --edition=2024 -O "$s/check_stream.rs" -o "$w/verifier"
build_adi() {
  python3 "$s/scale_build.py" --suite "$SUITE" --driver "$w/tools/release/examples/polybench_qualification" \
    --cli "$w/$1-cli" --out "$w/$2" "${@:3}" adi
}
build_adi before before --size mini --size small --size medium
build_adi after row-v1 --size mini --size small --size medium --size large
build_adi after row-xl --size extralarge
compare_adi() {
  python3 "$s/row_compare.py" --name adi --revision "$after" --verifier "$w/verifier" \
    --after "$w/$1" --out "$w/compare-$2" "${@:3}"
}
compare_adi row-v1 smaller --before "$w/before" --size mini --size small --size medium --repeats 4
compare_adi row-v1 large --size large
compare_adi row-xl xl --size extralarge
python3 "$s/test_row_staging.py" --before "$w/before-cli" --after "$w/after-cli" --out "$w/transfer.json"
```

Collect profiles separately. The trace records calls whose return addresses belong to the numerical entry. System sampling is stochastic, so the counts will vary. The output digests must match those of the timed applications.

```bash
(
  cd "$w/before/medium/adi"
  ./entry inputs > values.txt
  ./app values.txt entry 33556480 > "$w/medium.mech" &
  pid=$!
  sample "$pid" 2 1 -file "$w/profile-mech.txt"
  wait "$pid"
  ./entry 1 > "$w/medium.c" &
  pid=$!
  sample "$pid" 1 1 -file "$w/profile-c.txt"
  wait "$pid"
)
"$w/verifier" "$w/medium.c" "$w/medium.mech" 200x200
python3 "$s/row_profile.py" --before "$w/before" --after "$w/row-v1" \
  --mech-profile "$w/profile-mech.txt" --c-profile "$w/profile-c.txt" \
  --comparison "$w/compare-smaller" --out "$w/row-profile.json"
python3 "$s/row_pc.py" --folder "$w/row-xl/extralarge/adi" --suite "$SUITE" \
  --verifier "$w/verifier" --out "$w/row-pc.json"
python3 "$s/row_report.py" --work "$w" --out "$w/report"
```

The short EXTRALARGE profile uses the same public executable and a smaller time-step input. The C diagnostic passes the same step count to the pinned kernel. Its clocks are discarded. The two hot loops in this build lie at byte offsets 21892–22164 and 47188–47460 relative to the numerical entry. Disassembly shows flattened-coordinate division and remainder, comparisons with both boundaries, a choice of constant or old cell, and one store per cell. Use `otool -tvV` to check these ranges again if rebuilding changes the executable. No offsets participate in code generation.
