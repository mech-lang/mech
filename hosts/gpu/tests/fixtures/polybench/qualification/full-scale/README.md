# Public PolyBench evaluation beyond SMALL

[Ratios across all five sizes](RATIOS.md) · [All input types and sizes](INPUTS.md) · [Latest archived ratios](RESULTS.md) · [Frozen plan](PROTOCOL.md) · [Raw observations](observations.json.gz) · [Code identity checks](identity.json) · [Earlier MINI and SMALL results](../symbolic-scale/PUBLIC.md)

The measurement covers the 30 unmodified algorithms at the three remaining upstream sizes. Each source uses the same mechanical shape instantiation as SMALL. The numerical compiler and ordinary compact host are frozen. The benchmark runs the executable produced by `mech build --backend compact` with no changes to its object, wrapper or allocation strategy. The C entry uses the original kernel with prepared arrays. The C complete call allocates private and returned arrays inside its timer and charges their release. Mutable C arguments remain caller owned. Input creation, text I/O, cache preparation and correctness checks are outside both clocks. The Mech entry includes allocations made by the entry. The Mech complete call adds binding, destination or heap setup and cleanup.

The earlier larger-size sample used qualification workers. Their numerical object hashes and mechanically instantiated source hashes match all eight corresponding new public builds. A separate MINI preflight reproduced all 30 prior public executables byte for byte. Deriche's general rectangular instantiation introduces separate horizontal and vertical function names even for MINI, with identical generated code. No earlier observations enter these new ratios.

## Reading the evidence

The archive stores the input and output digests, clock samples in seconds, validation receipts, actor order, seeds, build details, compiler revision and executable hashes. The public report uses only ratios. Each pair comprises one C and one Mech launch at one timing boundary. Every launch includes an untimed warm-up. The survey uses the first paired observation only, with no additional repetitions. The scope record supersedes the original repetition count. The later screen record removes the launch limit and restricts the remaining measurements to compiled entry. Both boundaries were completed for the first 71 cases. Both EXTRALARGE ADI attempts were stopped before a complete pair was available. The final survey covers 89 entries and 71 complete calls. The subsequent [row-staging experiment](../selected-rows-scale/RESULTS.md) and [boundary optimization](../literal-runs-scale/RESULTS.md) are separate. All survey ratios are descriptive point estimates.

The streaming adapter avoids compiling array literals and oracles into the measuring programs. The entry adapter exports exactly the source inputs listed by the program artifact. It checks the declared integer extents against the pinned C header. C streams all result cells as binary doubles after the timed calculation. A separate checker reads ordinary Mech stdout, verifies all shapes and compares every cell to C. Subsequent identical streams must reproduce both hashes. The check covers the full backing matrix even for kernels where the upstream printer shows only a triangle. Complete-call C warm and actual outputs must match exactly.

No third-party programs or generated data files are in this directory. To replay the statistics from the repository root, use Python 3.14.

```bash
set -eu
export PYTHONDONTWRITEBYTECODE=1
s=scripts/numeric-scale
d=hosts/gpu/tests/fixtures/polybench/qualification/full-scale
python3 "$s/test_scale_report.py"
python3 "$s/scale_report.py" --verify "$d/observations.json.gz" --out "$d"
python3 "$s/scale_sizes.py" "$d/observations.json.gz" /tmp/mech-scale-ratios.md
diff -u "$d/RATIOS.md" /tmp/mech-scale-ratios.md
```

## Reproduce the native campaign

Use the scripts from this revision and the compiler from `d0c20f72e79212a74fe60eca3baed7c38b971f12`. The measurements here used Apple M3, the repository Rust toolchain, Apple Clang 15.0.0 and Python 3.14. Set `SUITE` to a local, unmodified PolyBench/C 4.2.1-beta source tree. All kernels, headers and support files are SHA-256 checked. Keep work files outside the source tree.

```bash
set -eu
export PYTHONDONTWRITEBYTECODE=1
s=scripts/numeric-scale
w=$(mktemp -d)
git worktree add --detach "$w/compiler" d0c20f72e79212a74fe60eca3baed7c38b971f12
(
  cd "$w/compiler"
  export CARGO_TARGET_DIR="$w/tools"
  cargo build -j 4 --release -p mech-gpu --features canonical-native-program,jit \
    --example polybench_qualification --config profile.release.package.mech-gpu.opt-level=0
  cargo build -j 4 --release -p mech --features cranelift_build --bin mech \
    --config profile.release.package.mech-gpu.opt-level=0 --config profile.release.package.mech.opt-level=0
)
rustc --edition=2024 -O "$s/check_stream.rs" -o "$w/verifier"
for cohort in full control; do
  extra=()
  if test "$cohort" = control; then extra=(--size mini); fi
  python3 "$s/scale_build.py" --suite "$SUITE" --cli "$w/tools/release/mech" \
    --driver "$w/tools/release/examples/polybench_qualification" \
    --out "$w/$cohort" --jobs 3 "${extra[@]}"
done
python3 "$s/stream_preflight.py" "$w/control" "$w/verifier"
python3 "$s/scale_identity.py" "$w/full" "$w/control" "$w/identity.json"
python3 "$s/scale_inputs.py" "$SUITE" "$w/full" "$w/INPUTS.md"
python3 "$s/scale_screen.py" --build "$w/full" --out "$w/campaign" --verifier "$w/verifier"
python3 "$s/scale_report.py" --campaign "$w/campaign" --out "$w/report"
python3 "$s/scale_report.py" --verify "$w/report/observations.json.gz" --out "$w/report"
```

The command above runs the current entry-only screen from scratch. For a separate run measuring both boundaries with the original launch limit, use `scale_once.py` instead. The archived campaign changed scope during collection. The replay command verifies its two segments directly, including the point where pending work was deferred. No interrupted call is counted as a timing.

The identity comparison is specific to the original toolchain and link environment. A changed compiler, host or SDK may change hashes. Keep that difference explicit. The runner takes an exclusive lock and appends one start record followed by a success or failure. To resume after an interruption, use the same run command and working directory. The script refuses a different frozen manifest and never overwrites completed pairs. The report command also works while the campaign is in progress.
