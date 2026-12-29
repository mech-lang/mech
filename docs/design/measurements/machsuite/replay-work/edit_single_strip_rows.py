from pathlib import Path
import subprocess
src=Path('paired-window-rows-reuse.rs').read_text()
dst=Path('single-strip-rows-reuse.rs')
old='    if height.is_multiple_of(2) && groups.saturating_mul(cells) <= 64 {'
assert src.count(old)==1
src=src.replace(old,'''    // A single vector includes both borders. Keep its compact loop:
    // there are no additional groups to share the extra row code.
    if groups > 1 && height.is_multiple_of(2) && groups.saturating_mul(cells) <= 64 {''')
src=src.replace('step == 2, height % 2 == 0','step == 2, groups > 1 && height % 2 == 0')
idx=src.index('#[test]\nfn complete_row_pairs_end')
src=src[:idx]+'''#[test]
fn row_pairing_requires_multiple_vectors_within_the_trip_budget() {
    for height in 3..=40 {
        assert_eq!(rows_per_trip(height, 1, 9), 1);
        assert_eq!(rows_per_trip(height, 2, 32), if height % 2 == 0 { 2 } else { 1 });
        assert_eq!(rows_per_trip(height, 2, 33), 1);
    }
}

'''+src[idx:]
dst.write_text(src)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
