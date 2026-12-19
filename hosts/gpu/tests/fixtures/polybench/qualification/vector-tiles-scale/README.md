# Streaming long vector updates

[Matched comparisons](RESULTS.md) · [Five-size matrix](MATRIX.md) · [Source revisions, raw observations, tests and PC samples](observations.json.gz)

The [preceding build](../literal-runs-scale/README.md) had 118 of 150 entry ratios below one. The three changes here brought all four larger Jacobi-1D cases below one at both boundaries. All 150 public builds were checked against that starting build. The other 146 numerical objects and linked applications retained their original hashes. The matrix carries forward those results, including missing complete calls. Differences in those historical clocks never enter the matched speedups.

## Work removed

1. Long proved affine spans now have a counted inner loop. The previous straight-line budget rejected long spans and fell through to generic indexing and finite masks. The new path validates the full source span, emits bounded groups of independent ordered expressions, shares neighboring loads and handles the remaining pairs and odd scalar separately.
2. When the source state machine proves alternating writers and a terminal return after the second update, centered maps can pass the first result directly to the second. A rolling pair keeps all required old values alive. Each result is computed once in source order. No first-stage interior cell is stored and read back.
3. The first pass can borrow the original input. The intermediate needs only its two unchanged endpoints. The compiler retains a single private result, including when the caller is eligible for automatic result placement. A zero-visit return copies the seed. Admission failure keeps the original sources available for checked replay.

The 4,000-cell case updates 3,998 interior cells per stage. Each pair of updates removes 31,984 bytes of intermediate stores, plus the loads that would read them. The last change removes a 32,000-byte private vector. These counts describe logical memory operations in generated code, not external memory traffic.

## Separate execution diagnostics

With 160,000 steps to extend sampling, 1,047 of 1,052 starting numerical samples landed in the two inner loops. Their byte ranges relative to `mech_compact_numeric_5` were [380, 528) and [556, 732). In the final compiled entry, 934 of 941 samples landed in [576, 752) relative to `mech_compact_closed_v2`. That loop loads nine two-element packs, executes both arithmetic stages using four lane extractions, and stores four packs per eight steady-state outputs. The full output digests agree. No extended run is included in the measurements.

The directional filter check compiles nine additional variants. They cover distinct coefficients, unequal operands, four packed remainders, odd spans, a large private bank, broadcast input and growth. Each runs with zero, one and multiple steps, signed zero, a large finite value, a selector miss and a malformed shape. The checker compares the previous and new executables and verifies all successful results against a separate scalar computation.

## Reproduction

Run from the repository root on Apple silicon. Use the upstream suite described in [the scale survey](../full-scale/README.md) and set `SUITE` to its absolute path. The script checks all upstream hashes. To regenerate the published tables from their raw observations, run

```bash
export PYTHONDONTWRITEBYTECODE=1
s=scripts/numeric-scale
q=hosts/gpu/tests/fixtures/polybench/qualification
python3 "$s/scale_progress.py" "$q/vector-tiles-scale"
```

The following commands collect a new comparison. Each group uses eight observations per size and boundary with the order of the two Mech builds reversed around a fresh strict C control on alternate observations. The first two groups originally used `row_compare.py` with the indicated parent revision. The last group and this replay use `scale_match.py`, which also verifies the ordinary layout when the compiler adds a direct result declaration. All results were bit-identical to C. These measurements have no confidence intervals.

```bash
set -eu
w=$(mktemp -d)
export CARGO_TARGET_DIR="$w/tools"
cargo build -j 4 --release -p mech-gpu --features canonical-native-program,jit \
  --example polybench_qualification --config profile.release.package.mech-gpu.opt-level=0
rustc --edition=2024 -O "$s/check_stream.rs" -o "$w/verifier"
build_scale_cli() {
  git worktree add --detach "$w/src-$1" "$1"
  (cd "$w/src-$1" && cargo build -j 4 --release -p mech --features cranelift_build --bin mech \
    --config profile.release.package.mech-gpu.opt-level=0 --config profile.release.package.mech.opt-level=0)
  cp "$w/tools/release/mech" "$w/cli-$1"
  python3 "$s/scale_build.py" --suite "$SUITE" --driver "$w/tools/release/examples/polybench_qualification" \
    --cli "$w/cli-$1" --out "$w/apps-$1" --size mini --size small --size medium --size large \
    --size extralarge "${@:2}"
}
match_scale() {
  python3 "$s/scale_match.py" --parent "$(git rev-parse "$1")" --revision "$(git rev-parse "$2")" \
    --before "$w/apps-$1" --after "$w/apps-$2" --name "$3" --out "$w/$4" \
    --verifier "$w/verifier" --repeats "$5" "${@:6}"
}
for rev in aad9613314 a0fbf1835b 5dac7991ff; do build_scale_cli "$rev" jacobi-1d; done
build_scale_cli f1637c59d1
vector_match() {
  match_scale "$1" "$2" jacobi-1d "$3" 8 --size small --size medium --size large --size extralarge
}
vector_match aad9613314 a0fbf1835b first
vector_match a0fbf1835b 5dac7991ff second
vector_match 5dac7991ff f1637c59d1 third
python3 "$s/test_vector_tiles.py" --before "$w/cli-aad9613314" --after "$w/cli-f1637c59d1" --out "$w/filter.json"
```

For separate PC sampling compile `row_pc.c` with `clang -O2 -dynamiclib`. Run the EXTRALARGE application on its normal input with only the step count replaced as above. Pass `entry 0` after the input filename, set `DYLD_INSERT_LIBRARIES` to the sampling library and set `ENTRY_START` to the hex address from `nm -n` for each symbol. Use `ENTRY_BYTES` of 792 and 1224 respectively. Check the disassembly in `app.project/entry.o` before interpreting offsets on a different toolchain.
