#!/bin/sh
set -eu
out=/private/tmp/mech-polybench-optimization/reflected-phase/verified-campaign
study=/private/tmp/mech-polybench-optimization/b-stream-timing/study-reflected-verified-ordinary
for stage in screen confirm; do
 for lane in whole prepared; do
  "$out/run-stage.sh" run "$lane" "$stage"
 done
done
for stage in screen confirm; do
 python3 /private/tmp/mech-polybench-optimization/b-stream-timing/campaign.py "$stage" --repo /Users/cim310/.codex/worktrees/polybench-pr1000/mech --out "$study"
done
