#!/bin/sh
set -eu

repository_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
audit="$repository_root/scripts/check-unsafe-boundaries.sh"
fixture=$(mktemp -d "${TMPDIR:-/tmp}/mech-unsafe-audit-tests.XXXXXX")
trap 'rm -rf "$fixture"' EXIT HUP INT TERM
allowlist="$fixture/allowlist"
output="$fixture/output"

reset_fixture() {
  rm -rf "$fixture/src"
  mkdir -p "$fixture/src"
  : > "$allowlist"
}

expect_rejection() {
  name=$1
  expected=$2
  if UNSAFE_BOUNDARY_ROOT="$fixture" \
    UNSAFE_BOUNDARY_ALLOWLIST="$allowlist" \
    "$audit" > "$output" 2>&1
  then
    echo "unsafe boundary fixture unexpectedly passed: $name" >&2
    exit 1
  fi
  if ! grep -Fq -- "$expected" "$output"; then
    echo "unsafe boundary fixture failed for the wrong reason: $name" >&2
    cat "$output" >&2
    exit 1
  fi
}

reset_fixture
printf 'fn main() { unsafe {} }\n' > "$fixture/src/unsafe_block.rs"
expect_rejection "unsafe block" "outside the exact allowlist"

reset_fixture
printf 'unsafe fn escape() {}\n' > "$fixture/src/unsafe_fn.rs"
expect_rejection "unsafe fn" "outside the exact allowlist"

reset_fixture
printf 'struct Marker;\nunsafe impl Sync for Marker {}\n' > "$fixture/src/unsafe_sync.rs"
expect_rejection "unsafe impl Sync" "outside the exact allowlist"

reset_fixture
printf 'fn cast(x: u32) -> f32 { transmute(x) }\n' > "$fixture/src/transmute.rs"
expect_rejection "transmute" "outside the exact allowlist"

reset_fixture
printf 'fn reclaim(ptr: *mut u8) { Box::from_raw(ptr); }\n' > "$fixture/src/from_raw.rs"
expect_rejection "raw pointer constructor" "outside the exact allowlist"

reset_fixture
printf 'fn read(xs: &[u8]) -> u8 { *xs.get_unchecked(0) }\n' > "$fixture/src/get_unchecked.rs"
expect_rejection "get_unchecked" "outside the exact allowlist"

reset_fixture
printf 'fn pointer(value: &u8) -> *const u8 { value as *const u8 }\n' > "$fixture/src/raw_pointer.rs"
expect_rejection "raw pointer" "outside the exact allowlist"

reset_fixture
printf 'src/example.rs|ffi|owner|missing justification\n' > "$allowlist"
printf 'fn main() {}\n' > "$fixture/src/example.rs"
expect_rejection "malformed allowlist" "expected five fields"

reset_fixture
printf 'src/stale.rs|ffi|owner|pointer validity|test fixture\n' > "$allowlist"
printf 'fn main() {}\n' > "$fixture/src/stale.rs"
expect_rejection "stale allowlist" "contains no audited unsafe syntax"

reset_fixture
mkdir -p "$fixture/src/directory"
printf 'src/directory|ffi|owner|pointer validity|test fixture\n' > "$allowlist"
expect_rejection "directory allowlist" "names a directory"

reset_fixture
printf 'fn main() { unsafe {} }\n' > "$fixture/src/allowed.rs"
printf 'src/allowed.rs|ffi|owner|pointer validity|documented fixture\n' > "$allowlist"
UNSAFE_BOUNDARY_ROOT="$fixture" \
  UNSAFE_BOUNDARY_ALLOWLIST="$allowlist" \
  "$audit" > "$output" 2>&1
grep -Fq "unsafe boundary audit passed" "$output"

reset_fixture
printf 'struct Worker;\nunsafe impl Send for Worker {}\n' > "$fixture/src/allowed.rs"
printf 'src/allowed.rs|ffi|owner|pointer validity|documented fixture\n' > "$allowlist"
expect_rejection "allowlisted unsafe Send" "globally prohibited"

reset_fixture
printf 'fn main() {}\n' > "$fixture/src/ordinary.rs"
printf 'static ACTIVE_RUNTIME_PROGRAM_HOST: u64 = 1;\n' > "$fixture/src/global only.rs"
expect_rejection "global without unsafe syntax" "globally prohibited"

reset_fixture
mkdir -p "$fixture/src/core/src"
printf '%s\n' \
  'pub struct OperationId(u64);' \
  'impl OperationId {' \
  '    pub const fn from_raw(raw: u64) -> Self {' \
  '        Self(raw)' \
  '    }' \
  '}' \
  'fn decode(raw: u64) {' \
  '    let operation = OperationId::from_raw(raw);' \
  '}' > "$fixture/src/core/src/function_catalog.rs"
UNSAFE_BOUNDARY_ROOT="$fixture" \
  UNSAFE_BOUNDARY_ALLOWLIST="$allowlist" \
  "$audit" > "$output" 2>&1
grep -Fq "unsafe boundary audit passed" "$output"

reset_fixture
snapshot=hosts/gpu/tests/fixtures/polybench/qualification/example/driver.rs
mkdir -p "$(dirname "$fixture/$snapshot")"
printf 'fn main() { unsafe {} }\n' > "$fixture/$snapshot"
printf '%s|polybench-snapshot|mech-gpu|test fixture|archived benchmark driver sha256=9e9a30b5ae673791d98988c44f737f9671b78a55336c0e4b2102b55cc8ef0092\n' "$snapshot" > "$allowlist"
UNSAFE_BOUNDARY_ROOT="$fixture" UNSAFE_BOUNDARY_ALLOWLIST="$allowlist" "$audit" > "$output" 2>&1
grep -Fq "unsafe boundary audit passed" "$output"
cp "$fixture/$snapshot" "$fixture/$snapshot.copy.rs"
expect_rejection "unlisted driver copy" "outside the exact allowlist"
rm "$fixture/$snapshot.copy.rs"
printf 'unsafe fn added() {}\n' >> "$fixture/$snapshot"
expect_rejection "changed driver" "qualification source changed"
printf '%s|ffi|owner|test fixture|unpinned\n' "$snapshot" > "$allowlist"
expect_rejection "unpinned driver" "qualification source needs an exact snapshot"

echo "unsafe boundary audit fixtures passed"
