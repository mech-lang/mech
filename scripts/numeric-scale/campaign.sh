#!/bin/bash
# Inputs are receipts and already linked, qualified executables. No builds
# or diagnostic calls run in the timed process. A partial run is never reused.
set -eu
work=${1:?working directory}
old=${2:?reviewed artifacts}
controls=${3:?strict MINI controls}
tools=$(cd "$(dirname "$0")" && pwd)
revision=de8fe4993183db6a67620d683c88095cf0a058bc
export PYTHONDONTWRITEBYTECODE=1
for suite in cli-mini cli-small worker-mini worker-small medium large;do
    size=${suite##*-}
    flags=()
    case "$size" in
      mini) flags+=(--mini "$old/frozen" --controls "$controls"); previous="$old/revised-cli";;
      small) flags+=(--data "$old/small2"); previous="$work/old-public-small";;
      *) flags+=(--data "$work/data-$size");;
    esac
    case "$suite" in
      cli-*) flags+=(--old-public "$previous" --new-public "$work/public-$size");;
    esac
    echo "Starting $suite"
    python3 "$tools/paired.py" --revision "$revision" --label "$suite" --out "$work/timing-$suite" \
      --candidate "$work/rev-$size" "${flags[@]}" >"$work/timing-$suite.log" 2>&1
    echo "Archived $suite"
done
# Secondary mechanism check. The pre-wide objects must equal the separate
# narrow ablation binaries from the reviewed qualification.
python3 "$tools/paired.py" --revision "$revision" --previous 5b31bb0ce51c36892e38dbf03c79c93cc2ead5e1 --label product-width \
 --out "$work/timing-product-width" --candidate "$work/rev-mini" --mini "$old/base" --controls "$controls" \
 syrk syr2k >"$work/timing-product-width.log" 2>&1
python3 "$tools/applications.py" measure --revision "$revision" --label livermore --out "$work/livermore-apps" >"$work/timing-livermore.log" 2>&1
echo 'Archived Livermore'
