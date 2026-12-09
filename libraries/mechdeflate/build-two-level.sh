#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")" && pwd)
compiler=${1:?path to the standard release mech executable}
output=${2:?new package directory}
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
python3 "$root/assemble-level6.py" > "$stage/mechdeflate_level6.mec"
"$compiler" --no-config build "$root/mechdeflate.mec" \
    --backend cranelift --emit compact-library \
    --compiler-config "$root/compiler.mcfg" \
    --native-compile-limits "$root/native-compile-limits.json" \
    --mechdeflate-level6 "$stage/mechdeflate_level6.mec" "$root/level6.mcfg" \
        "$root/level6-native-compile-limits.json" \
    --out "$output"
