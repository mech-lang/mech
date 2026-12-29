from pathlib import Path
import difflib

root = Path('./mech')
directory = Path('hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/ranges')
changes = [
    ('clipped.rs', '''    pub(super) fn recorded_width(&self) -> Option<u64> {
        self.counted.as_ref().map(|range| range.width)
    }''', '''    pub(super) fn packed_members(&self, clipped_capacity: u32) -> Option<u64> {
        let counted = self.counted.as_ref()?;
        let clipped_capacity = u64::from(clipped_capacity);
        // A temporary for the full domain can be as large as the original
        // cursor stream. Reserve optional packing only for a strict subspan.
        if clipped_capacity >= counted.max_index {
            return None;
        }
        clipped_capacity.checked_mul(counted.width)
    }'''),
    ('schedule.rs', '''                let max_members = grid
                    .recorded_width()?
                    .checked_mul(u64::from(self.capacity))?;''',
     '''                let max_members = grid.packed_members(self.capacity)?;'''),
]
patches = []
for file,old,new in changes:
    path = directory / file
    source = (root / path).read_text()
    assert source.count(old) == 1, file
    update = source.replace(old,new)
    patches += difflib.unified_diff(source.splitlines(keepends=True), update.splitlines(keepends=True),
                                    f'a/{path}', f'b/{path}')
Path('subdomain-neighbor-spans-refinement.patch').write_text(''.join(patches))
