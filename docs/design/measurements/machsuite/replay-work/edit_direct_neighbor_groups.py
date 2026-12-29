from pathlib import Path
src=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')
for suffix,name in [('paired/origins.rs','origins'),('ranges/schedule/origins.rs','schedule')]:
 p=(src/suffix).read_text()
 if name=='origins':
  p=p.replace("        inputs: &Inputs,\n    ) -> Vec<Value> {", "        inputs: &Inputs,\n        direct_only: bool,\n    ) -> Vec<Value> {",1)
  p=p.replace('''        // Bound duplication of the general arithmetic body. The existing
        // proof already limits streams and carried accumulators.
        if self.guard.plan.arm.ops.len() <= 32 {''','''        // Duplicate a bounded arithmetic body only in direct schedules.
        // A schedule with a separate packing path already emits both
        // record and packed-span traversal in the same function.
        if direct_only && self.guard.plan.arm.ops.len() <= 32 {''')
  assert p.count('direct_only')==2
 else:
  p=p.replace('''            |b, start, stop, carried, inputs| pair.reduce(fold, b, start..stop, carried, inputs),''','''            |b, start, stop, carried, inputs| {
                pair.reduce(fold, b, start..stop, carried, inputs, cache.packed.is_none())
            },''')
  assert 'cache.packed.is_none()' in p
 Path('direct-neighbor-groups-'+name+'.rs').write_text(p)
