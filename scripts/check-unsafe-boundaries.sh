#!/bin/sh
set -eu

script_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
repository_root=${UNSAFE_BOUNDARY_ROOT:-$script_root}
allowlist=${UNSAFE_BOUNDARY_ALLOWLIST:-$repository_root/scripts/unsafe-boundaries.allowlist}

case "$allowlist" in
  /*) ;;
  *) allowlist="$repository_root/$allowlist" ;;
esac

fail() {
  echo "unsafe boundary audit failed: $*" >&2
  exit 1
}

[ -f "$allowlist" ] || fail "allowlist does not exist: $allowlist"

temporary_directory=$(mktemp -d "${TMPDIR:-/tmp}/mech-unsafe-audit.XXXXXX")
trap 'rm -rf "$temporary_directory"' EXIT HUP INT TERM
allowlisted_paths="$temporary_directory/allowlisted-paths"
rust_files="$temporary_directory/rust-files"
: > "$allowlisted_paths"

unsafe_syntax='unsafe[[:space:]]*(\{|fn|impl|trait|extern)|#\[unsafe[[:space:]]*\('
prohibited_syntax='(^|[^[:alnum:]_])(transmute(_copy)?|from_raw|from_raw_parts(_mut)?|ptr::(read|write|copy|copy_nonoverlapping)|NonNull::new_unchecked|get_unchecked(_mut)?|unwrap_unchecked|unreachable_unchecked|assume_init)[[:space:]]*[:<(]|Value::as_unchecked|\.as_unchecked[[:space:]]*[(<]'
raw_pointer_syntax='(\*|as[[:space:]]+\*)[[:space:]]*(const|mut)[[:space:]]+[[:alnum:]_:(<\[]'

global_prohibited='ACTIVE_RUNTIME_PROGRAM_HOST|RuntimeProgramHostTarget|ActiveRuntimeProgramHostGuard|CURRENT_RUNTIME_(PTR|TARGET)|RUNTIME_(PTR|TARGET)_TLS|unsafe[[:space:]]+impl[[:space:]]+(Send|Sync)|journal[^[:space:](]*_unchecked|_unchecked[^[:space:](]*journal'

code_matches() {
  matches=$(grep -En -- "$1" "$2" || [ "$?" -eq 1 ]) || fail "cannot inspect $2"
  [ -n "$matches" ] || return 0
  matches=$(printf '%s\n' "$matches" |
    grep -Ev '^[0-9]+:[[:space:]]*(//|/\*|\*)' || true)

  # Catalog IDs are transparent u64 newtypes, so their from_raw constructors
  # do not create pointers or bypass initialization. Keep the broad raw-memory
  # audit while excluding only complete, standalone calls to those two types.
  matches=$(printf '%s\n' "$matches" |
    grep -Ev '^[0-9]+:[[:space:]]*(let[[:space:]]+[[:alnum:]_]+[[:space:]]*=[[:space:]]*)?(OperationId|RuntimeFunctionId)::from_raw\((\*?[[:alnum:]_]+|0x[[:xdigit:]_]+|[[:digit:]_]+)\)[,;][[:space:]]*$' || true)

  case "$2" in
    src/core/src/function/catalog.rs|*/src/core/src/function/catalog.rs|\
    src/core/src/function_catalog.rs|*/src/core/src/function_catalog.rs)
      matches=$(printf '%s\n' "$matches" |
        grep -Ev '^[0-9]+:[[:space:]]*pub[[:space:]]+const[[:space:]]+fn[[:space:]]+from_raw\(raw:[[:space:]]*u64\)[[:space:]]*->[[:space:]]*Self[[:space:]]*\{[[:space:]]*$' || true)
      ;;
  esac

  printf '%s\n' "$matches"
}

line_number=0
while IFS= read -r line || [ -n "$line" ]; do
  line_number=$((line_number + 1))
  case "$line" in
    ''|'#'*) continue ;;
  esac

  previous_ifs=$IFS
  IFS='|'
  set -- $line
  IFS=$previous_ifs
  [ "$#" -eq 5 ] || fail "malformed allowlist line $line_number: expected five fields"
  path=$1
  category=$2
  owner=$3
  invariant=$4
  justification=$5
  [ -n "$path" ] || fail "malformed allowlist line $line_number: path is empty"
  [ -n "$category" ] || fail "malformed allowlist line $line_number: category is empty"
  [ -n "$owner" ] || fail "malformed allowlist line $line_number: owner is empty"
  [ -n "$invariant" ] || fail "malformed allowlist line $line_number: invariant is empty"
  [ -n "$justification" ] || fail "malformed allowlist line $line_number: justification is empty"

  case "$path" in
    /*|..|../*|*/..|*/../*)
      fail "allowlist line $line_number is not an exact repository-relative path: $path"
      ;;
  esac
  [ ! -d "$repository_root/$path" ] ||
    fail "allowlist line $line_number names a directory: $path"
  [ -f "$repository_root/$path" ] ||
    fail "allowlisted file does not exist: $path"
  # Historical benchmark drivers retain their measured native calls. A
  # path alone never authorizes a changed copy, even in the same directory.
  case "$path" in
    hosts/gpu/tests/fixtures/polybench/qualification/*)
      [ "$category" = "polybench-snapshot" ] ||
        fail "qualification source needs an exact snapshot: $path"
      if command -v sha256sum >/dev/null 2>&1; then
        digest=$(sha256sum < "$repository_root/$path")
      else
        digest=$(shasum -a 256 < "$repository_root/$path")
      fi
      [ "$justification" = "archived benchmark driver sha256=${digest%% *}" ] ||
        fail "qualification source changed, re-audit native calls: $path"
      ;;
  esac
  if grep -Fqx -- "$path" "$allowlisted_paths"; then
    fail "duplicate allowlist entry: $path"
  fi
  printf '%s\n' "$path" >> "$allowlisted_paths"

  allowlisted_matches=$(code_matches \
    "$unsafe_syntax|$prohibited_syntax|$raw_pointer_syntax" \
    "$repository_root/$path")
  if [ -z "$allowlisted_matches" ]; then
    fail "stale allowlist entry contains no audited unsafe syntax: $path"
  fi
done < "$allowlist"

cd "$repository_root"
# Check all Rust files in batches before filtering individual lines. Keep
# global prohibitions in this first pass even for an allowlisted file.
patterns="$unsafe_syntax|$prohibited_syntax|$raw_pointer_syntax|$global_prohibited"
find . \
  \( -path './.git' -o -path './target' -o -path './vendor' \) -prune \
  -o -type f -name '*.rs' -exec sh -c '
    pattern=$1
    shift
    grep -El -- "$pattern" "$@" || [ "$?" -eq 1 ]
  ' sh "$patterns" {} + > "$temporary_directory/candidates" || fail "cannot inspect Rust sources"
sed 's#^\./##' "$temporary_directory/candidates" | sort > "$rust_files"

while IFS= read -r path; do
  if grep -Fqx -- "$path" "$allowlisted_paths"; then
    continue
  fi
  matches=$(code_matches \
    "$unsafe_syntax|$prohibited_syntax|$raw_pointer_syntax" \
    "$path")
  if [ -n "$matches" ]; then
    echo "unsafe boundary audit failed: prohibited code exists outside the exact allowlist: $path" >&2
    echo "$matches" >&2
    exit 1
  fi
done < "$rust_files"

while IFS= read -r path; do
  global_matches=$(code_matches "$global_prohibited" "$path")
  if [ -n "$global_matches" ]; then
    echo "unsafe boundary audit failed: globally prohibited runtime architecture or manual safety promise exists: $path" >&2
    echo "$global_matches" >&2
    exit 1
  fi
done < "$rust_files"

echo "unsafe boundary audit passed"
