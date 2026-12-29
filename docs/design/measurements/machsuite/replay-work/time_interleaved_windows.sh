set -eu
stem=$1
previous=$2
sha=$3
test "$(cat "$stem-compiler/commit")" = "$sha"
python3 costed-square-leaves-focused-tests.py "$stem" > "$stem-tests-summary.log"
rg -q '628 passed; 0 failed' "$stem-tests-summary.log"
python3 - "$stem" <<'PY'
import sys
from pathlib import Path
from recover_workers import read
s = sys.argv[1]
assert len(read(Path(s+'-qualified/qualification.json'))) == 30
assert sum(read(Path(s+'-replay/results.json')).values()) == 1544
assert sum(row['checks'] for row in read(Path(s+'-direct/results.json')).values()) == 576
PY
python3 time_recovered_matrix.py --accepted "$previous-qualified" --candidate "$stem-qualified" --out "$stem-matched" --baseline-compiler "$previous-compiler" --candidate-compiler "$stem-compiler" --match-changed-entry > "$stem-timing.log" 2>&1
for size in small stock large; do
    python3 check_sparse_placement.py "$stem-placement-stencil2d-$size" --baseline "$previous-qualified" --candidate "$stem-qualified" --measurement "$stem-matched/results.json" --case "stencil2d/$size" --placement 0x2e00 --placement 0x2e80 > "$stem-placement-$size.log" 2>&1
done
python3 attribute_interleaved_windows.py "$previous" "$stem" --timed > "$stem-placement-audit.log" 2>&1
python3 "$stem-verify.py"
python3 "$stem-verify-placement.py"
