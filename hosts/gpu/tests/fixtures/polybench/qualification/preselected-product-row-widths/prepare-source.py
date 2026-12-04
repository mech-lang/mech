"""Build a trial that selects the two full-row widths before looping over row pairs."""
import difflib
from pathlib import Path

repo = Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
program = Path('hosts/gpu/src/native_artifact/program')
changes = []


def read(name):
    path = program / name
    return path, (repo/path).read_text()


def update(path, before, after):
    assert before != after
    changes.extend(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True),
                                        fromfile=f'a/{path}', tofile=f'b/{path}'))


path, source = read('codegen/numeric_product_rows.rs')
begin = source.index('/// Advance an admitted pair of output rows')
end = source.index('#[cfg(test)]', begin)
old = source[begin:end]
marker = '        let width = pairs * 2;\n'
body = old[old.index(marker):old.index('        b.ins().jump(done, &[]);')]
body = ''.join(line[4:] if line.startswith('    ') else line for line in body.splitlines(keepends=True))
new = '''/// Widths supported by the bounded full-row register tile.
pub(in crate::native_artifact::program) fn paired_columns() -> impl Iterator<Item = i64> {
    (12..=MAX_PAIRED_COLUMNS).step_by(2)
}

/// Advance an admitted pair of output rows through the reduction once.
/// Matrix leaves are based at the first output row of the pair.
pub(in crate::native_artifact::program) fn emit_paired_full_width(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    columns: Value,
    inner: Value,
    epilogue: &dyn ProductCell,
    done: Block,
    fallback: Block,
) {
    let mut widths = cranelift_frontend::Switch::new();
    let choices: Vec<_> = paired_columns().map(|width| {
        let entry = b.create_block();
        widths.set_entry((width / 2) as u128, entry);
        (width, entry)
    }).collect();
    let pairs = b.ins().ushr_imm(columns, 1);
    widths.emit(b, pairs, fallback);
    for (width, entry) in choices {
        b.switch_to_block(entry);
        emit_at_paired_width(b, left, right, output, width, inner, epilogue);
        b.ins().jump(done, &[]);
    }
}

/// Emit one two-row tile after its width has been selected by the caller.
pub(in crate::native_artifact::program) fn emit_at_paired_width(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    width: i64,
    inner: Value,
    epilogue: &dyn ProductCell,
) {
    debug_assert!(paired_columns().any(|columns| columns == width));
'''+body.replace('    let width = pairs * 2;', '    let pairs = (width / 2) as usize;').replace('        pairs as usize,','        pairs,')+'''}

'''
update(path, source, source[:begin]+new+source[end:])

path, source = read('codegen/numeric_product.rs')
after = source.replace('MAX_PAIRED_COLUMNS, PRODUCT_TILE_ROWS, emit_paired_full_width, row_bands,',
                       'MAX_PAIRED_COLUMNS, PRODUCT_TILE_ROWS, emit_at_paired_width, emit_paired_full_width,\n    paired_columns, row_bands,')
update(path, source, after)

path, source = read('compact/automatic_product_rows.rs')
after = source.replace('use super::{Placement, Plan, frame, load};', 'use super::{Placement, Plan, frame, load, signature};')
after = after.replace('    NativeCompileError,\n', '    NativeCompileError, compiler::backend,\n', 1)
after = after.replace('use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC, types};',
                      'use cranelift_codegen::ir::{Block, InstBuilder, SigRef, Signature, Value, condcodes::IntCC, types};')
after = after.replace('use cranelift_frontend::FunctionBuilder;',
                      'use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Switch};\nuse cranelift_module::{FuncId, Linkage, Module};')
after = after.replace('use std::collections::BTreeMap;', 'use std::collections::{BTreeMap, BTreeSet};')
place = '''pub(super) struct PairKernel {
    signature: Signature,
    inputs: Vec<usize>,
    widths: Vec<(i64, FuncId)>,
}

#[derive(Clone, Copy)]
struct PairCall<'a> {
    signature: SigRef,
    function: Value,
    inputs: &'a [usize],
}

impl PairKernel {
    fn select<'a, M: Module>(
        &'a self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        columns: Value,
        fallback: Block,
    ) -> PairCall<'a> {
        let mut widths = Switch::new();
        let entries: Vec<_> = self.widths.iter().map(|&(width, function)| {
            let entry = b.create_block();
            widths.set_entry((width / 2) as u128, entry);
            (entry, function)
        }).collect();
        let selected = b.create_block();
        let function = b.append_block_param(selected, types::I64);
        let pairs = b.ins().ushr_imm(columns, 1);
        widths.emit(b, pairs, fallback);
        for (entry, function) in entries {
            b.switch_to_block(entry);
            let function = module.declare_func_in_func(function, b.func);
            let address = b.ins().func_addr(types::I64, function);
            b.ins().jump(selected, &[address.into()]);
        }
        b.switch_to_block(selected);
        let signature = b.import_signature(self.signature.clone());
        PairCall { signature, function, inputs: &self.inputs }
    }
}

'''
after = after.replace('fn row_offset(', place+'fn row_offset(',1)
methods = '''    fn scalar_producer(self, plan: &Plan) -> bool {
        self.producer.epilogue.ops.iter()
            .flat_map(|(_, sources)| sources)
            .all(|source| match *source {
                Source::Node(_) => true,
                Source::External(at) => !plan.inputs[at].matrix,
            })
    }

    pub(super) fn define_pair_kernels<M: Module>(
        self, module: &mut M, plan: &Plan,
    ) -> Result<Option<[PairKernel; 2]>, NativeCompileError> {
        if !self.scalar_producer(plan) {
            return Ok(None);
        }
        let producer = self.producer.epilogue_inputs();
        let consumer = self.consumer.epilogue_inputs();
        // Four argument registers carry the product itself. Keep the epilogue
        // words in the other four instead of building a separate packet.
        if producer.len() > 4 || consumer.len() > 4 {
            return Ok(None);
        }
        Ok(Some([
            self.producer.define_pair_kernel(module, plan, producer)?,
            self.consumer.define_pair_kernel(module, plan, consumer)?,
        ]))
    }

'''
after = after.replace("    pub(super) fn emit(\n        self,", methods+"    pub(super) fn emit<M: Module>(\n        self,\n        module: &mut M,",1)
after = after.replace('        allow_packed: bool,\n', '        allow_packed: bool,\n        pair_kernels: Option<&[PairKernel; 2]>,\n',1)
begin = after.index('        let scalar_producer =')
end = after.index('            let fast =',begin)
after = after[:begin]+'''        if allow_packed && self.scalar_producer(plan) {
'''+after[end:]
after = after.replace('            b.switch_to_block(full_pairs);\n', '''            b.switch_to_block(full_pairs);
            // Both widths are invariant across row pairs. Each width has one
            // producer or consumer body, independent of the other width.
            let calls = pair_kernels.map(|[producer, consumer]| [
                producer.select(module, b, producer_columns, packed),
                consumer.select(module, b, columns, packed),
            ]);
''',1)
begin = after.index('            let produced = b.create_block();')
end = after.index('            let next = b.ins().iadd_imm(row, 2);',begin)
after = after[:begin]+'''            self.producer.emit_pair(
                b, pair_input, coefficients, tile, producer_columns, producer_inner, &leaves,
                calls.map(|[producer, _]| producer), packed,
            );
            let bias = self.consumer.rebased_leaves(b, row, columns, &leaves);
            let to = row_offset(b, row, columns);
            let destination = b.ins().iadd(output, to);
            self.consumer.emit_pair(
                b, tile, right, destination, columns, inner, &bias,
                calls.map(|[_, consumer]| consumer), packed,
            );
'''+after[end:]
methods = '''    fn epilogue_inputs(self) -> Vec<usize> {
        self.epilogue.ops.iter().flat_map(|(_, sources)| sources)
            .filter_map(|source| match *source {
                Source::External(at) => Some(at),
                Source::Node(_) => None,
            })
            .collect::<BTreeSet<_>>().into_iter().collect()
    }

    fn define_pair_kernel<M: Module>(
        self,
        module: &mut M,
        plan: &Plan,
        inputs: Vec<usize>,
    ) -> Result<PairKernel, NativeCompileError> {
        let signature = signature(module, 4 + inputs.len(), 0);
        let mut widths = Vec::new();
        for width in numeric_product::paired_columns() {
            let name = format!("mech_compact_f64_row_pair_{}_{}", self.product.site, width);
            let function = module.declare_function(&name, Linkage::Local, &signature).map_err(backend)?;
            let mut context = module.make_context();
            context.func.signature = signature.clone();
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let args = b.block_params(entry);
            let [left, right, output, inner] = args[..4].try_into().expect("product ABI");
            let mut leaves: Vec<_> = plan.inputs.iter().map(|input| (left, !input.matrix)).collect();
            for (&at, &word) in inputs.iter().zip(&args[4..]) {
                leaves[at].0 = word;
            }
            let cell = CompactProductCell {
                ops: &self.epilogue.ops, inputs: &leaves, transposed_left: false,
            };
            numeric_product::emit_at_paired_width(&mut b, left, right, output, width, inner, &cell);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            module.define_function(function, &mut context).map_err(backend)?;
            widths.push((width, function));
        }
        Ok(PairKernel { signature, inputs, widths })
    }

    fn emit_pair(
        self,
        b: &mut FunctionBuilder<'_>,
        left: Value,
        right: Value,
        output: Value,
        columns: Value,
        inner: Value,
        leaves: &[(Value, bool)],
        selected: Option<PairCall<'_>>,
        fallback: Block,
    ) {
        if let Some(call) = selected {
            let mut args = vec![left, right, output, inner];
            args.extend(call.inputs.iter().map(|&at| leaves[at].0));
            b.ins().call_indirect(call.signature, call.function, &args);
        } else {
            let done = b.create_block();
            let cell = CompactProductCell {
                ops: &self.epilogue.ops, inputs: leaves, transposed_left: false,
            };
            numeric_product::emit_paired_full_width(
                b, left, right, output, columns, inner, &cell, done, fallback,
            );
            b.switch_to_block(done);
        }
    }

'''
after = after.replace("impl Product<'_> {\n", "impl Product<'_> {\n"+methods,1)
update(path, source, after)

path, source = read('compact/automatic_products.rs')
start = source.index('fn body<M: Module>')
head, tail = source[:start], source[start:]
after = head + tail.replace('''    let id = module
        .declare_function(symbol, Linkage::Local, &signature)''', '''    let pair_kernels = if let Some(schedule) = row_tiling.filter(|_| allow_packed_rows) {
        schedule.define_pair_kernels(module, plan)?
    } else {
        None
    };
    let id = module
        .declare_function(symbol, Linkage::Local, &signature)''', 1)
after = after.replace('''            schedule.emit(&mut b, plan, packet, out, rows, bytes, &pointers, allow_packed_rows)?;''', '''            schedule.emit(
                module, &mut b, plan, packet, out, rows, bytes, &pointers,
                allow_packed_rows, pair_kernels.as_ref(),
            )?;''', 1)
update(path, source, after)

Path(__file__).with_name('planned.patch').write_text(''.join(changes))
