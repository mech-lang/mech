#!/bin/sh
set -eu
repo=/Users/cim310/.codex/worktrees/polybench-pr1000/mech
base=/private/tmp/mech-polybench-optimization
out="$base/transactional-projection/reviewed/measurement"
case "$2" in screen|confirm) ;; *) exit 2;; esac
case "$1" in
  whole)
    exec python3 "$repo/scripts/benchmark-polybench-automatic-storage.py" run --repo "$repo" --case gramschmidt --previous "$out/whole-previous" --candidate "$out/whole-candidate" --control "$base/gram-complete-control/control" --strict-kernel "$base/rebuilt-c/gramschmidt" --lane whole --phase "$2" --out "$out/whole-$2" ;;
  prepared)
    exec python3 "$base/b-stream-timing/campaign.py" "$2" --repo "$repo" --out "$out/prepared" ;;
  *) exit 2;;
esac
