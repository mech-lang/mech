#!/bin/bash
# Relink the full public cohorts after the ABI-only follow-up.
set -eu
work=${1:?working directory}
old=${2:?prior artifacts}
controls=${3:?strict MINI controls}
tools=$(cd "$(dirname "$0")" && pwd)
revision=f5693ab7288ba73c4f4c52acdcd7f416a5fd826a
export PYTHONDONTWRITEBYTECODE=1
python3 "$tools/../numeric-transfer/public-contract.py" --cli "$work/cli-packet" >"$work/packet-contract.log" 2>&1
for size in mini small;do
    data=(--reference "$work/rev-$size")
    if test "$size" = small;then data+=(--data "$old/small2");fi
    python3 "$tools/public_build.py" --cli "$work/cli-packet" --out "$work/packet-$size" \
        "${data[@]}" >"$work/packet-$size.log" 2>&1
done
python3 "$tools/public_identity.py" --work "$work" --previous "$old" --out "$work/public-identity.json.gz"
for size in mini small;do
    if test "$size" = small;then
        data=(--data "$old/small2")
        prev=$work/old-public-small
    else
        data=(--mini "$old/frozen" --controls "$controls")
        prev=$old/revised-cli
    fi
    label="packet-$size"
    python3 "$tools/paired.py" --revision "$revision" --label "$label" --out "$work/timing-$label" \
        --candidate "$work/rev-$size" "${data[@]}" --old-public "$prev" --new-public "$work/packet-$size" \
        >"$work/timing-$label.log" 2>&1
    echo "Archived $label"
done
