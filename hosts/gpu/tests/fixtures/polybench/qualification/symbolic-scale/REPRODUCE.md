# Reproduce the scale comparisons

The Apple silicon machine used the repository Rust toolchain, Python 3.14 and Apple Clang 15.0.0 (clang-1500.3.9.4). The build scripts require macOS `time -l`, `nm` and `otool`. Use the evaluation checkout for the scripts. Set `SUITE` to an unmodified PolyBench/C 4.2.1-beta tree and keep generated inputs and reference sources outside Git. The SHA checks bind the upstream C, headers and support files. All case names below are test harness selectors.

## Verify published observations

Run from the repository root using Bash. The bootstrap and balance checks operate entirely on the stored observations. They do not require the compilers or external sources.

```bash
set -eu
export PYTHONDONTWRITEBYTECODE=1
s=scripts/numeric-scale
e=hosts/gpu/tests/fixtures/polybench/qualification/symbolic-scale
python3 "$s/report.py" "$e"/{screen-small,screen-mini,rows-run-small,rows-run-mini,interference2}.json.gz --out /tmp/mech-scale-development.md
diff -u "$e/DEVELOPMENT.md" /tmp/mech-scale-development.md
python3 "$s/alignment.py" verify --archive "$e/alignment.json.gz"
python3 "$s/report.py" "$e"/{cli-mini,cli-small,worker-mini,worker-small,medium,large,livermore,product-width}.json.gz --out /tmp/mech-scale-results.md
diff -u "$e/RESULTS.md" /tmp/mech-scale-results.md
python3 "$s/overview.py" "$e" --out /tmp/mech-scale-summary.md
diff -u "$e/SUMMARY.md" /tmp/mech-scale-summary.md
python3 "$s/host_report.py" "$e" --out /tmp/mech-scale-host.md
diff -u "$e/HOST.md" /tmp/mech-scale-host.md
python3 "$s/evidence.py" --out "$e"
git diff --exit-code -- "$e/ELIGIBILITY.md"
```

The launch order uses seed 687311. The shared analysis routine uses bootstrap seed 531005. The archived launch vectors contain every observation in seconds. The tables give ratios and percent speedups. The statistic for unchanged code shares the original observations. Archive `plan` fields include revisions and randomization seeds. Each lane includes the exact command identities by SHA-256, per-block orders, output hashes, actor aliases, original source hash and numerical object hashes. Application artifacts instead store the source, output and executable hashes under the plan. Linked hashes vary across SDKs, link locations and toolchains.

## Build

Use a fresh working directory with adequate build space. The Rust package overrides affect compiler tools. Cranelift produces the measured numerical code, and rustc builds the generated host in release mode. For the extra product-width control, `base` is the pre-wide revision, while `frozen` under `previous` is the reviewed worker. The latter was built from 90d0f2feb1, with identical GPU and harness sources to aa64cf88d4. The public executable was built with the cache-walk correction in b4e7c477c6. Build the previous pair at aa64cf88d4 to regenerate both at once.

```bash
repo=$PWD
work=$(mktemp -d /tmp/mech-symbolic.XXXXXX)
old=$work/previous
mkdir -p "$old"
t=scripts/numeric-transfer
git worktree add --detach "$work/earlier" 5b31bb0ce51c36892e38dbf03c79c93cc2ead5e1
git worktree add --detach "$work/before" aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc
git worktree add --detach "$work/after" de8fe4993183db6a67620d683c88095cf0a058bc
build_driver() {
  (cd "$1" && CARGO_TARGET_DIR="$work/tools" cargo build -j 4 --release -p mech-gpu \
    --features canonical-native-program,jit --example polybench_qualification \
    --config profile.release.package.mech-gpu.opt-level=0)
  cp "$work/tools/release/examples/polybench_qualification" "$2"
}
build_cli() {
  (cd "$1" && CARGO_TARGET_DIR="$work/host" cargo build -j 4 --release -p mech \
    --features cranelift_build --bin mech --config profile.release.package.mech-gpu.opt-level=0 \
    --config profile.release.package.mech.opt-level=0)
  cp "$work/host/release/mech" "$2"
}
build_driver "$work/earlier" "$old/earlier"
build_driver "$work/before" "$old/frozen-driver"
build_driver "$work/after" "$work/qualified"
build_cli "$work/before" "$old/cli7"
build_cli "$work/after" "$work/cli-frozen"
python3 scripts/prepare-polybench-c.py --suite "$SUITE" --output "$work/c-raw"
python3 scripts/prepare-polybench-complete-suite.py --repo "$repo" --suite "$SUITE" \
  --raw-build "$work/c-raw" --strict-dir "$work/c-raw" --out "$work/controls"
python3 scripts/qualify-polybench-proofs.py --repo "$repo" --driver "$old/earlier" --out "$old/base"
python3 scripts/qualify-polybench-proofs.py --repo "$repo" --driver "$old/frozen-driver" --out "$old/frozen"
python3 "$t/sizes.py" prepare --suite "$SUITE" --out "$old/small2"
python3 "$t/sizes.py" qualify --out "$old/small2" --driver "$old/frozen-driver"
python3 "$t/public.py" --cli "$old/cli7" --out "$old/revised-cli" --reference "$old/frozen"
python3 "$s/public_build.py" --cli "$old/cli7" --out "$work/old-public-small" --data "$old/small2"
```

## Qualify and time the frozen compiler

Run all build and instrumentation jobs before timing. The comparison script creates fresh output paths and refuses to overwrite completed or partial campaigns.

```bash
python3 "$s/qualify.py" --driver "$work/qualified" --out "$work/rev-mini"
python3 "$s/qualify.py" --driver "$work/qualified" --out "$work/rev-small" --data "$old/small2"
python3 "$s/public_build.py" --cli "$work/cli-frozen" --out "$work/public-mini" --reference "$work/rev-mini"
python3 "$s/public_build.py" --cli "$work/cli-frozen" --out "$work/public-small" --reference "$work/rev-small" --data "$old/small2"
python3 "$t/public-contract.py" --cli "$work/cli-frozen"
python3 "$s/geometry.py" --driver "$work/qualified" --out "$work/geometry"
python3 "$t/generality.py" --driver "$work/qualified" --reference "$old/base" --out "$work/generality"
python3 scripts/test-column-reduction-groups.py --driver "$work/qualified" --out "$work/groups"
python3 scripts/test-polybench-proof-transfer.py --driver "$work/qualified" --reference "$old/base" --out "$work/previous-six"
for size in medium large; do
  python3 "$s/validation.py" --dataset "$size" --out "$work/data-$size" --driver "$old/frozen-driver" --suite "$SUITE"
done
python3 "$s/qualify.py" --driver "$work/qualified" --out "$work/rev-medium" --data "$work/data-medium" lu ludcmp fdtd-2d heat-3d jacobi-2d jacobi-1d
python3 "$s/qualify.py" --driver "$work/qualified" --out "$work/rev-large" --data "$work/data-large" durbin jacobi-1d
curl -fsSL https://netlib.org/benchmark/livermore -o "$work/livermore"
python3 "$s/external.py" --cli "$work/cli-frozen" --reference "$work/livermore" --out "$work/external-public"
python3 "$s/applications.py" build --base "$old/frozen-driver" --driver "$work/qualified" --external "$work/livermore" --out "$work/livermore-apps"
python3 "$s/placement.py" --work "$work" --previous "$old"
bash "$s/campaign.sh" "$work" "$old" "$work/controls"
```

## Isolate the components

Build drivers with the same function at 09764bf44e (reviewed decisions), e86f8dc7f2 (storage), f067b6adcd (prefix), eb80e279e4 (periodic windows), 6231c57829 (tiles) and fe72eb61cf (reduction schedules) in separate detached checkouts. The ordinary driver and the decision-enabled invocation must agree on object bytes and all non-diagnostic metadata. Run `inventory.py --driver DRIVER --small "$old/small2" --out DIR` to collect both sizes.

- Use `qualify.py` as above at the windows revision with the SMALL name list `fdtd-2d heat-3d jacobi-2d lu ludcmp`, and at the tile revision with the first three names. On MINI use `heat-3d`. For the windows comparison run `paired.py` against the reviewed workers with `--data "$old/small2"` or `--mini "$old/frozen" --controls "$work/controls"`. Supply `--revision FULL_SHA --label LABEL --out NEW_DIR --candidate QUALIFIED_DIR`. For tiles add `--reference WINDOWS_QUALIFIED_DIR --previous WINDOWS_FULL_SHA`. Check each archive with `paired.py --verify NEW_DIR/run.json.gz`.
- For interference run `applications.py build --base "$old/frozen-driver" --driver SCHEDULE_DRIVER --out NEW_DIR`, then `applications.py measure --out NEW_DIR --revision SCHEDULE_FULL_SHA`. Extract the exact schedule costs with `python3 "$s/reduction_costs.py" --folder NEW_DIR --archive NEW_DIR/run.json.gz --out NEW_DIR/reduction-costs.json`. The archived early reader error came from requesting a diagnostic field on an older executable. The corrected reader uses absent fields as unknown. Both builds ran before any interference timing.
- For the same-link intervention run `alignment.py prepare --public "$old/revised-cli" --reference "$old/frozen" --out NEW_DIR` then `alignment.py measure --out NEW_DIR --archive FILE`. The recorded preflight for odd line lengths initially required a specific vector placement. Odd programs correctly selected guarded windows. The final tests require a proved stencil or window and verify every cell at both boundaries.
- For the selected products run `python3 "$t/work.py" --before "$old/base" --after "$old/frozen" --out "$work/arms.json"`. Check the candidate object digests before attributing these counts. This reconstructs reached arithmetic, packed loads and loop branches from the selected assembly and iteration geometry. The static count does not measure hardware cycles.

## Fixed-link destination diagnostic

The four preliminary CLI cases exercise the emitted direct ABI on MINI. The diagnostic binary varies the destination choice via the two low bits of the cache byte argument. Integer division by eight discards them before the cache walk. Each flag is used for both warm-up and timed calls. The entry arm always goes through the packet and serves as a negative control. All direct whole-call arms fail the diagnostic if they decline. The dedicated aligned and shifted output arms differ by one double. The numerical object is unchanged, the host is a separate link, and these observations stay out of the formal cohorts.

```bash
python3 "$s/destination.py" prepare --public "$work/public-mini" --reference "$work/rev-mini" --out "$work/destination"
python3 "$s/destination.py" measure --out "$work/destination" --archive "$work/destination.json.gz"
python3 "$s/destination.py" verify --archive "$e/destination.json.gz"
```

## Regenerate the proof and storage receipts

The receipts expect a baseline explanation run, the frozen builds above, the transfer and contract logs, and the following filtered Cargo checks. Redirect the outputs of `public-contract.py`, `geometry.py`, `generality.py`, `test-column-reduction-groups.py` and `test-polybench-proof-transfer.py` to `$work/{contract,geometry,generality,groups,previous-six}.log` respectively when running those commands. The frozen numerical sources can also be built at the evaluation checkout. The only subsequent changes are qualification, documentation and evidence.

```bash
git worktree add --detach "$work/decisions" 09764bf44e
build_driver "$work/decisions" "$work/decision-driver"
python3 "$s/inventory.py" --driver "$work/decision-driver" --small "$old/small2" --out "$work/before-inventory"
python3 "$t/work.py" --before "$old/base" --after "$old/frozen" --out "$work/arms.json"
tests=(cargo test --release -p mech-gpu --features canonical-native-program,jit --config profile.release.package.mech-gpu.opt-level=0 -j 3)
"${tests[@]}" --lib -- native_artifact::program::codegen:: native_artifact::program::compact:: \
  native_artifact::program::prepare:: transactional_projection_consumers_ --test-threads 2 >"$work/native-tests.log" 2>&1
"${tests[@]}" --test canonical_artifact_polybench -- --test-threads 2 >"$work/polybench-tests.log" 2>&1
cargo test --release -p mech -p mech-runtime --features mech/cranelift_build,mech-runtime/source --lib \
  --config profile.release.package.mech-gpu.opt-level=0 --config profile.release.package.mech.opt-level=0 -j 3 \
  -- matrix_shapes_are_checked_rectangles cli::commands::build:: --test-threads 2 >"$work/cli-tests.log" 2>&1
mkdir -p "$work/receipts"
python3 "$s/evidence.py" --work "$work" --previous "$old" --out "$work/receipts"
```

Driver measurements in a fresh run will differ. The MINI and SMALL object digests from the diagnostic revision should match the starting revision. For every revised application the script checks that the ordinary object, decision-enabled object and decoded object match. It also compares the numerical object used by the CLI with the one used by the qualification harness. Check `tests`, `geometry`, `qualification`, `external_public` and `placement` in the compressed JSON. The last field records the complete Mach-O text hash and low twelve bits of each visible compact symbol. These are within-page offsets, independent of the process slide.

## Follow-up on changed public executables

Use the frozen comparisons to identify every public case with a negative upper endpoint on its paired speedup at either boundary. Add the large positive MINI SYRK shift as a directional control. This is a follow-up diagnostic. The selection uses no validation workload and never replaces a comparison.

```bash
python3 "$s/launch.py" measure --work "$work" --previous "$old" --out "$work/launch" --archive "$work/launch.json.gz"
python3 "$s/launch.py" verify --archive "$e/launch.json.gz"
```

Each of the two executables uses both launch contexts (argument vector, input path, working directory). The files contain identical input bytes. Each block gives all four combinations one turn in each position. The archive contains 12 balanced blocks, hashes of the linked functions up to the following visible text symbol, entry offsets, argument lengths and individual percentile intervals over 5,000 resampled blocks. The first two `binary_on_*` ratios compare new/old binaries in a common context. The `path_on_*` ratios compare the new/old launch context for a fixed executable. The original absolute directory lengths matter for reproducing this diagnostic. Never interpret these ratios as Mech/C.
