from pathlib import Path
import subprocess
base=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')
def patch(file,changes):
    path=base/file
    s=path.read_text()
    key=path.name
    assert s==Path('compact-schedule-'+key).read_text()
    for x,y in changes:
        assert s.count(x)==1,x
        s=s.replace(x,y)
    dest=Path('full-domain-schedule-'+key)
    dest.write_text(s)
    subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dest)],check=True)
patch('ranges/clipped.rs',[('pub(super) fn packed_members(', 'pub(super) fn subspan_members('),('on_schedule_miss: bool','local_bounds: bool'),('if on_schedule_miss {','if local_bounds {')])
patch('ranges.rs',[('    pub(super) fn packed_span_bytes(&self)', '''    // A full-domain schedule never had a separate member span to
    // stage. Keep its shared address expressions available to the
    // backend. Restrict local placement to the clipped subspan path.
    pub(super) fn subspan_schedule(&self) -> bool {
        self.schedule_capacity()
            .and_then(|capacity| self.grid.as_ref()?.subspan_members(capacity))
            .is_some()
    }

    pub(super) fn packed_span_bytes(&self)''')])
patch('ranges/schedule.rs',[('grid.packed_members(', 'grid.subspan_members('),('cache.prepare(b, grid, &params, first, ordinary);', 'cache.prepare(b, grid, &params, first, ordinary, plan.subspan_schedule());'),('        ordinary: Block,\n    ) -> Records {','        ordinary: Block,\n        local_bounds: bool,\n    ) -> Records {'),('grid.intervals(b, params, first, ordinary, true)', 'grid.intervals(b, params, first, ordinary, local_bounds)')])
patch('paired/origins.rs',[('        let bases = inputs','''        let local_bases = fold.outer.as_ref().is_some_and(|plan| plan.subspan_schedule());
        let bases = inputs'''),('                b.func.preserve_value_placement(base);','''                if local_bases {
                    b.func.preserve_value_placement(base);
                }''')])
p=Path('full-domain-schedule-clipped.rs')
s=p.read_text()
tag='    #[test]\n    fn table_and_stream_must_use_the_same_scaled_digits()'
assert s.count(tag)==1
s=s.replace(tag,'''    #[test]
    fn only_strict_counted_subspans_use_local_placement() {
        let mut grid = Grid {
            axes: vec![Axis { id: 0, base: 0, stride: 1, width: 4, allowed: 1..5 }],
            active: Arm { steps: vec![], bounds: [B(1), B(1)] },
            counted: Some(Counted {
                table: 0,
                scales: vec![1],
                width: 7,
                max_index: 4,
                max_offset: 21,
            }),
        };
        let capacity = grid.schedule_capacity().unwrap();
        assert_eq!(grid.subspan_members(capacity), None);
        grid.axes[0].width -= 1;
        assert_eq!(grid.subspan_members(grid.schedule_capacity().unwrap()), Some(21));
        grid.counted = None;
        assert_eq!(grid.subspan_members(1), None);
    }

'''+tag)
p.write_text(s)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(p)],check=True)
