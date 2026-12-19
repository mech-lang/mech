# Reproducing the public compact evaluation

Use the repository revision containing this file. The compilers are pinned
separately. The experiment ran on Apple silicon with the repository's Rust
toolchain and Apple Clang. Install Python 3.14, Xcode command-line tools
and the pinned Rust toolchain. Supply an unmodified local PolyBench/C
4.2.1-beta tree in `SUITE`. The script uses its own validation harness and
does not require upstream C sources in this repository.

## Review without running native programs

From the repository root, run the following commands. They read a
compressed JSON archive, check the hashes against the manifests, reconstruct
the statistics from the individual samples, check launch balance and
regenerate every timing table.

```sh
q=hosts/gpu/tests/fixtures/polybench/qualification/public-compact
tools=scripts/numeric-transfer
python3 -B "$tools/evidence.py" "$q/observations.json.gz"
python3 -B "$tools/tables.py" "$q/observations.json.gz" | diff - "$q/TABLES.md"
```

These checks cannot independently recover a binary from its hash. The next
steps regenerate the objects and applications locally. Linked executable
identities can differ with the linker, SDK, working directory or toolchain.

## Build the two compilers and the public driver

Use a fresh absolute output directory. Retain these shell variables across
the remaining commands. Both extra checkouts are detached.

```sh
set -eu
: "${SUITE:?set SUITE to the absolute path to PolyBench/C 4.2.1-beta}"
repo=$(pwd)
out=$(mktemp -d)
tools="$repo/scripts/numeric-transfer"
before=5b31bb0ce51c36892e38dbf03c79c93cc2ead5e1
revised=90d0f2feb1150dcacd1fb38bc670eeb89f251585
git worktree add --detach "$out/reviewed" "$before"
git worktree add --detach "$out/revised" "$revised"

build_driver() {
  (cd "$1" && CARGO_TARGET_DIR="$out/objects" cargo build --release \
    -p mech-gpu --features canonical-native-program,jit --example polybench_qualification)
  cp "$out/objects/release/examples/polybench_qualification" "$out/$2-driver"
}
build_driver "$out/reviewed" base
build_driver "$out/revised" frozen
(cd "$out/revised" && CARGO_TARGET_DIR="$out/public-build" cargo build --release \
  -p mech --features cranelift_build --bin mech -j 4 \
  --config profile.release.package.mech-gpu.opt-level=0 \
  --config profile.release.package.mech.opt-level=0)
cp "$out/public-build/release/mech" "$out/cli6"
python3 -B "$tools/public-contract.py" --cli "$out/cli6"
python3 -B "$tools/build-ablation.py" "$out/diagnostic-driver" "$out/objects"
```

The two CLI overrides affect the build tools. The emitted application is
linked at release optimization. The experiment verifies the resulting
numerical object against the ordinary release qualification driver. The
ablation script uses a disposable source copy and cleans only the
`mech-gpu` package in its dedicated build directory. Use the published
evaluation checkout for that script so the source of the GPU compiler
must match the revised commit.

## Build controls and qualify execution

```sh
git diff --exit-code "$revised" -- hosts/gpu/src scripts/polybench_compact
python3 -B scripts/prepare-polybench-c.py --suite "$SUITE" --output "$out/c-raw"
python3 -B scripts/prepare-polybench-complete-suite.py --repo "$repo" --suite "$SUITE" \
  --raw-build "$out/c-raw" --strict-dir "$out/c-raw" --out "$out/controls"
for version in base frozen; do
  python3 -B scripts/qualify-polybench-proofs.py --repo "$repo" \
    --driver "$out/$version-driver" --out "$out/$version"
done
python3 -B "$tools/public.py" --cli "$out/cli6" --out "$out/ordinary" --reference "$out/frozen"
python3 -B "$tools/sizes.py" prepare --suite "$SUITE" --out "$out/small2"
python3 -B "$tools/sizes.py" qualify --driver "$out/frozen-driver" --out "$out/small2"
python3 -B "$tools/generality.py" --driver "$out/frozen-driver" --out "$out/generality" --reference "$out/base"
python3 -B scripts/test-column-reduction-groups.py --driver "$out/frozen-driver" --out "$out/frozen-groups"
python3 -B scripts/test-polybench-proof-transfer.py --driver "$out/frozen-driver" \
  --reference "$out/base" --out "$out/previous-six"
python3 -B "$tools/controls.py" --driver "$out/diagnostic-driver" --out "$out/off" \
  --before "$out/base" --after "$out/frozen"
python3 -B "$tools/work.py" --before "$out/base" --after "$out/frozen" --out "$out/work.json"
python3 -B "$tools/profile.py" --objects "$out/base" --out "$out/profile" \
  2mm cholesky correlation durbin fdtd-2d gramschmidt jacobi-1d syr2k syrk
python3 -B "$tools/profile.py" --objects "$out/frozen" --out "$out/after-profile" syrk syr2k
prepare_transfer() {
  python3 -B "$tools/compare.py" prepare --reviewed "$out/base-driver" \
    --revised "$out/frozen-driver" --ablation "$out/diagnostic-driver" "$@"
}
prepare_transfer --out "$out/measurement"
prepare_transfer --filter-diagnostic --out "$out/filter-check"
```

The timing workers never load the profiler. The profile host repeatedly
invokes the ordinary generated object and restores the input. Sampling
uses macOS `sample`. The assembly census uses `otool` and checks the source
geometry, emitted group widths, inner loops, and number of ordered terms.
The baseline profile originally included process startup. The profiler
now waits for the host to enter its work loop, so absolute sample counts
will differ.

## Run once and archive

Run these commands sequentially on a quiet machine. The comparison
rejects reused output directories. Preserve the run even if some or all
estimates get worse. Keep every later campaign in a separate directory.

```sh
python3 -B "$tools/campaign.py" measure --revision "$revised" --out "$out/campaign" \
  --before "$out/base" --after "$out/frozen" --controls "$out/controls" \
  --public "$out/ordinary" --small "$out/small2" --ablation "$out/off"
python3 -B "$tools/compare.py" measure --out "$out/measurement"
python3 -B "$tools/compare.py" measure --out "$out/filter-check"
python3 -B "$tools/evidence.py" --pack "$out" "$out/observations.json.gz"
python3 -B "$tools/tables.py" "$out/observations.json.gz" > "$out/TABLES.md"
git worktree remove "$out/reviewed"
git worktree remove "$out/revised"
```

The archive contains both control and application hashes, observations in
seconds, the worker selected at each launch position, validation receipts,
profile summaries and reduction loop bodies. No third-party C source or
local binary is included.
