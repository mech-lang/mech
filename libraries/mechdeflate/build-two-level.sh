#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")" && pwd)
compiler=${1:?path to the standard release mech executable}
output=${2:?new package directory}
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
assembled="$stage/mechdeflate_level6.mec"
python3 "$root/assemble-level6.py" > "$assembled"
# During qualification the standalone and combined compiles share one
# lexical source identity. Check the staged input against a fresh assembly.
level6=${3:-$assembled}
if [[ "$level6" != "$assembled" ]]; then
    [[ -f "$level6" && "$(basename "$level6")" == mechdeflate_level6.mec ]]
    cmp "$assembled" "$level6"
fi
"$compiler" --no-config build "$root/mechdeflate.mec" \
    --backend cranelift --emit compact-library \
    --compiler-config "$root/compiler.mcfg" \
    --native-compile-limits "$root/native-compile-limits.json" \
    --library-docs "$root/SOURCE-NOTICES.md" "$root/CONSUMER.md" \
    --library-default 12 --library-entry 6 "$level6" "$root/level6.mcfg" \
        "$root/level6-native-compile-limits.json" \
    --out "$output"
