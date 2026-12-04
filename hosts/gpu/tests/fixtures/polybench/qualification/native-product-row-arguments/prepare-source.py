"""Use ordinary typed native arguments for the private row-tiled numerical body."""
import difflib
from pathlib import Path
import subprocess

repo = Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
root = Path('hosts/gpu/src/native_artifact/program/compact')
base = 'cde6e24ec550c640aad031339bfd1ebaa32ad40e'
patch = []


def baseline(name):
    path = root/name
    source = subprocess.check_output(['git','show',f'{base}:{path}'], cwd=repo, text=True)
    return path, source


def edit(path, source, candidate):
    assert source != candidate
    patch.extend(difflib.unified_diff(source.splitlines(keepends=True), candidate.splitlines(keepends=True),
                                      fromfile=f'a/{path}', tofile=f'b/{path}'))


def indent(source):
    return ''.join('    '+line if line.strip() else line for line in source.splitlines(keepends=True))


path, source = baseline('automatic_product_rows.rs')
candidate = source.replace('use super::{Placement, Plan, frame, load};', 'use super::{Placement, Plan, frame};')
candidate = candidate.replace('            "capacity_rule":', '            "arguments": "native inputs and three proved column extents",\n            "capacity_rule":',1)
candidate = candidate.replace('''        packet: Value,
        output: Value,
        rows: Value,''','''        geometry: [Value; 4],
        output: Value,''',1)
a = candidate.index('        let at = plan.inputs.len();')
z = candidate.index('        let leaves = plan',a)
candidate = candidate[:a]+'''        let [rows, producer_columns, producer_inner, columns] = geometry;
        // The consumer's left operand is exactly the producer's result.
        let inner = producer_columns;
'''+candidate[z:]
edit(path,source,candidate)

path, source = baseline('automatic_products.rs')
a = source.index('fn body<M: Module>(')
head, candidate = source[:a], source[a:]
head += '''/// The row-tiled body consumes borrowed addresses and F64 scalars directly.
/// Its three product extents include the intermediate width once.
fn row_tiling_signature<M: Module>(module: &M, plan: &Plan) -> Signature {
    let mut signature = module.make_signature();
    signature.params = plan.inputs.iter()
        .map(|port| if port.matrix { types::I64 } else { types::F64 })
        .chain([types::I64; 5])
        .map(AbiParam::new).collect();
    signature
}

'''
candidate = candidate.replace('    let signature = signature(module, 2 + usize::from(row_tiling.is_some() || packed_edge.is_some()), 0);', '''    let signature = if row_tiling.is_some() {
        row_tiling_signature(module, plan)
    } else {
        signature(module, 2 + usize::from(packed_edge.is_some()), 0)
    };''',1)
a=candidate.index('        let packet = b.block_params(entry)[0];')
z=candidate.index('        b.ins().return_(&[]);',a)
old=candidate[a:z]
exit_before_code=old.index('        if let Some(schedule) = row_tiling {')
start_generic=old.index('        } else if stream_column {')
assert old.endswith('        }\n')
generic=old[:exit_before_code]+'        if stream_column {'+old[start_generic+len('        } else if stream_column {'):]
new='''        if let Some(schedule) = row_tiling {
            let args = b.block_params(entry).to_vec();
            let (inputs, sizes) = args.split_at(plan.inputs.len());
            let [out, rows, producer_columns, producer_inner, columns] =
                sizes.try_into().map_err(|_| backend("row product argument geometry"))?;
            let pointers = plan.inputs.iter().zip(inputs).map(|(port, &arg)| {
                let bits = if port.matrix {
                    arg
                } else {
                    b.ins().bitcast(types::I64, MemFlags::new(), arg)
                };
                (port.value, bits)
            }).collect();
            schedule.emit(
                &mut b, plan, [rows, producer_columns, producer_inner, columns], out, bytes,
                &pointers, allow_packed_rows,
            )?;
        } else {
'''+indent(generic)+'''        }
'''
candidate=candidate[:a]+new+candidate[z:]
a=candidate.index('        let packet = frame(&mut b, ready.arguments.len() * 8)?;')
z=candidate.index('        if let Some(view) = output {',a)
old=candidate[a:z]
old=old.replace('        let kernel = module.declare_func_in_func(body, b.func);\n','',1)
old=old.replace('        } else if row_tiled {\n            b.ins().call(kernel, &[packet, pointer, ready.result.rows]);\n','',1)
new='''        let kernel = module.declare_func_in_func(body, b.func);
        if row_tiled {
            let at = plan.inputs.len();
            let mut args: Vec<_> = plan.inputs.iter().zip(&ready.arguments).map(|(port, &arg)| {
                if port.matrix { arg } else { b.ins().bitcast(types::F64, MemFlags::new(), arg) }
            }).collect();
            args.extend([
                pointer, ready.result.rows, ready.arguments[at + 1],
                ready.arguments[at + 2], ready.arguments[at + 4],
            ]);
            b.ins().call(kernel, &args);
        } else {
'''+indent(old)+'''        }
'''
candidate=candidate[:a]+new+candidate[z:]
edit(path,source,head+candidate)

Path(__file__).with_name('planned.patch').write_text(''.join(patch))
