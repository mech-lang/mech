#!/bin/sh
set -eu
repo=/Users/cim310/.codex/worktrees/polybench-pr1000/mech
base=/private/tmp/mech-polybench-optimization
out="$base/reflected-phase/verified-campaign"
strict=/Users/cim310/mech-lang/benchmarks/experiments/polybench/pr1000-20261125/build/v4.2.1-mini/durbin
case "$1" in plan|run) ;; *) exit 2;; esac
case "$2" in whole|prepared) ;; *) exit 2;; esac
case "$3" in screen|confirm) ;; *) exit 2;; esac
exec python3 "$repo/scripts/benchmark-polybench-automatic-storage.py" "$1" --repo "$repo" --case durbin --previous "$out/durbin-previous" --candidate "$out/durbin-candidate" --control "$out/control" --strict-kernel "$strict" --lane "$2" --phase "$3" --out "$out/$2-$3"
