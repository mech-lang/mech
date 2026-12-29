from pathlib import Path as Path
from difflib import unified_diff
import subprocess
import sys
root=Path('./mech')
program=Path('hosts/gpu/src/native_artifact/program')
new={}
def edit(name,fn):
    p=program/(name+'.rs')
    text=(root/p).read_text()
    new[p]=text,fn(text)
def sub(s,x,y,n=1):
    assert s.count(x)==n,(x,s.count(x))
    return s.replace(x,y)
def region(s,start,end,fn):
    a=s.index(start)
    b=s.index(end,a+len(start)) if end else len(s)
    return s[:a]+fn(s[a:b])+s[b:]
def reductions(s):
    s=sub(s,'pub(in crate::native_artifact) struct CompactMapOutput {','''/// A private reduction of an entire map in its physical row-major order.
/// Only a successful checked traversal makes the accumulated value usable.
#[derive(Clone, Copy)]
pub(in crate::native_artifact) struct MapSquares {
    pub sum: cranelift_frontend::Variable,
    pub valid: cranelift_frontend::Variable,
}

impl MapSquares {
    pub fn declare(b: &mut FunctionBuilder<'_>) -> Self {
        let sum = b.declare_var(types::F64);
        let valid = b.declare_var(types::I8);
        let state = Self { sum, valid };
        state.reset(b);
        state
    }

    pub fn reset(self, b: &mut FunctionBuilder<'_>) {
        let empty = b.ins().f64const(0.0);
        let no = b.ins().iconst(types::I8, 0);
        b.def_var(self.sum, empty);
        b.def_var(self.valid, no);
    }
}

pub(in crate::native_artifact) struct CompactMapOutput {
    pub squares: Option<MapSquares>,''')
    s=sub(s,'    source_words: Option<(Value, Value)>,\n    miss: Block,','    source_words: Option<(Value, Value)>,\n    squares: Option<MapSquares>,\n    miss: Block,')
    for site, nextsite in [('fn emit_from_views_inner(', 'struct MapSquares'),('fn emit_region_with_selection(', 'fn emit_region_recorded('),('fn emit_region_recorded(', 'fn emit_region_transactional('),('fn emit_region_transactional(', 'fn emit_region_selected(')]:
        s=region(s,site,nextsite,lambda part: sub(part,'        None,\n        miss,\n','        None,\n        None,\n        miss,\n'))
    s=sub(s,'        source_words,\n        miss,\n        None,','        source_words,\n        output.as_ref().and_then(|o| o.squares),\n        miss,\n        None,')
    return region(s,'super::numeric_map::emit_with_selection(',None,lambda part: sub(part,'            matrices.admitted,\n','            matrices.admitted,\n            squares,\n'))
edit('codegen/numeric_phase_reductions',reductions)
def without_squares(s):
    import re
    x,n=re.subn(r'(?m)^(\s*)current_rectangle: None,',r'\1current_rectangle: None,\n\1squares: None,',s)
    assert n==1
    return x
for name in ['linear_map_body','projection_transition','projection_stack_map']:edit('compact/'+name,without_squares)
def map_fn(s):
    s=sub(s, '        &[],\n        complete,\n        miss,\n        malformed,','        &[],\n        None,\n        complete,\n        miss,\n        malformed,')
    for name,after,param in [('emit_with_selection','emit_recorded','squares'),('emit_recorded','emit_transactional','None'),('emit_transactional','emit_selected','None'),('emit_selected',None,'squares')]:
        def change(t):
            if param=='squares':
                t=sub(t,'    complete: Block,\n    miss: Block,','    squares: Option<super::numeric_phase_reductions::MapSquares>,\n    complete: Block,\n    miss: Block,')
            if name!='emit_selected':
                t=sub(t,'        admitted,\n        complete,\n','        admitted,\n        '+param+',\n        complete,\n')
            else:
                t=sub(t,'                whole_output_initialized,\n                complete,\n','                whole_output_initialized,\n                squares,\n                complete,\n')
            return t
        s=region(s,'fn '+name+'(',('fn '+after+'(' if after else None),change)
    return s
edit('codegen/numeric_map',map_fn)
def cells(s):
    s=sub(s,'use super::*;\nmod fixed_line;', '''use super::*;
use super::super::numeric_phase_reductions::MapSquares;
mod fixed_line;''')
    s=sub(s,'    loop_bounds: &mut Vec<super::super::numeric_transaction::LoopBound>,\n','    loop_bounds: &mut Vec<super::super::numeric_transaction::LoopBound>,\n    squares: Option<MapSquares>,\n')
    s=sub(s,'    let start_row = if rectangular && has_rows && has_columns {','''    // Interleaving rows would reorder the consumer's additions. A paired
    // column still supplies two adjacent terms of the same ordered fold.
    let start_row = if squares.is_none() && rectangular && has_rows && has_columns {''')
    s=sub(s,'        masks.push(b, result, vector);\n        let row = b.ins().imul(at_y, source_columns);','''        masks.push(b, result, vector);
        if let Some(squares) = squares {
            let sum = b.use_var(squares.sum);
            let next = if vector {
                super::paired_terms::add_pair(b, sum, result, result)
            } else {
                let square = f64_arithmetic(b, NativeScalarOp::F64Mul, result, result);
                f64_arithmetic(b, NativeScalarOp::F64Add, sum, square)
            };
            b.def_var(squares.sum, next);
        }
        let row = b.ins().imul(at_y, source_columns);''')
    s=sub(s,'                [one, row_start], columns, rectangular, destination, None, &mut Vec::new(),','                [one, row_start], columns, rectangular, destination, None, &mut Vec::new(), None,')
    s=sub(s,'    whole_initialized: Option<Value>,\n    complete: Block,','    whole_initialized: Option<Value>,\n    squares: Option<MapSquares>,\n    complete: Block,')
    for a,b,pass_arg in [('fn emit(','fn emit_recorded(','squares'),('fn emit_recorded(','fn emit_transactional(','None'),('fn emit_transactional(','fn register_window(','None')]:
        s=region(s,a,b,lambda x:sub(x,'        complete,\n','        '+pass_arg+',\n        complete,\n'))
    s=sub(s,'Some((same_cell, miss)), None, complete,','Some((same_cell, miss)), None, None, complete,')
    s=sub(s,'    recorded: Option<[u64; 2]>,\n    complete: Block,','    recorded: Option<[u64; 2]>,\n    squares: Option<MapSquares>,\n    complete: Block,')
    s=sub(s,'    // Selection already proves one exact source edge.', '''    // A reduction can follow one complete, dense traversal. Selected
    // windows, transposed output and transactional replay keep their own order.
    let squares = squares.filter(|_| {
        frame.is_some()
            && transaction.is_none()
            && selection.is_none()
            && grouping.is_none()
            && region.rectangle.is_some()
            && region.transpose.is_none()
            && matches!(recipe.paths.as_slice(), [path] if path.predicates.is_empty())
    });
    // Selection already proves one exact source edge.''')
    s=sub(s,'                    &mut loop_bounds,\n                )?;','                    &mut loop_bounds,\n                    squares,\n                )?;')
    s=sub(s,'    masks.validate(b, slow);\n    // Same complete-prefix', '''    masks.validate(b, slow);
    if let Some(squares) = squares {
        let ready = b.ins().iconst(types::I8, 1);
        b.def_var(squares.valid, ready);
    }
    // Same complete-prefix''')
    s=sub(s,'args[5], args[4], None, None, complete,','args[5], args[4], None, None, None, complete,')
    s=sub(s,"fn function(source: &str) -> Function {","fn function(source: &str, reduce: bool) -> Function {")
    s=sub(s,'assert_eq!(recipe.paths.len(), 2);','assert_eq!(recipe.paths.len(), if reduce { 1 } else { 2 });')
    s=sub(s,'            // The production caller validates complete frames/spans.', '''            let squares = reduce.then(|| MapSquares::declare(&mut b));
            // The production caller validates complete frames/spans.''')
    s=sub(s,'args[5], args[4], None, None, None, complete,','args[5], args[4], None, None, squares, complete,')
    s=sub(s,'            let fast = b.ins().iconst(types::I64, 0);\n            b.ins().return_(&[fast]);','''            let fast = if let Some(squares) = squares {
                let valid = b.use_var(squares.valid);
                let sum = b.use_var(squares.sum);
                let bits = b.ins().bitcast(types::I64, MemFlags::new(), sum);
                let invalid = b.ins().iconst(types::I64, -1);
                b.ins().select(valid, bits, invalid)
            } else {
                b.ins().iconst(types::I64, 0)
            };
            b.ins().return_(&[fast]);''')
    s=sub(s,'    fn compile(source: &str) -> (cranelift_jit::JITModule, Kernel, String) {','''    fn compile(source: &str) -> (cranelift_jit::JITModule, Kernel, String) {
        compile_map(source, false)
    }
    fn compile_map(source: &str, reduce: bool) -> (cranelift_jit::JITModule, Kernel, String) {''')
    s=sub(s,'context.func = function(source);','context.func = function(source, reduce);')
    s=sub(s,'    #[test]\n    fn affine_map_cells_direct_dynamic', '''    #[test]
    fn affine_map_cells_fold_published_rows_in_order_with_odd_tails() {
        let source = SOURCE.replace(
            "((j > cut<u64>)? | true => a[i,j] - x[i] * y[j] | false => a[i,j])",
            "(a[i,j] - x[i] * y[j])",
        );
        let (_module, kernel, _asm) = compile_map(&source, true);
        let sentinel = 0xbad0_bad0_bad0_bad0;
        for rows in [1, 2, 3, 6] {
            for cols in 1..=17 {
                let x = (0..rows).map(|i| i as f64 * 0.125).collect::<Vec<_>>();
                let y = (0..cols).map(|i| i as f64 - 0.375).collect::<Vec<_>>();
                let mut a = vec![1.0; rows * cols];
                // Large terms make splitting the reduction or mixing rows
                // observable even when every cell result agrees.
                a[cols - 1] = 134_217_728.0;
                let mut dst = vec![sentinel; a.len() + 2];
                let mut frame = Frame::default();
                for exceptional in [false, true, false] {
                    let last = a.len() - 1;
                    a[last] = if exceptional { f64::INFINITY } else { -0.0 };
                    frame.next = 0;
                    // SAFETY: all input spans and the disjoint output have
                    // the exact extents passed to this generated function.
                    let result = unsafe {
                        kernel(
                            &mut frame, a.as_ptr(), x.as_ptr(), y.as_ptr(),
                            dst.as_mut_ptr().add(1), rows as u64, cols as u64,
                            0, rows as u64, cols as u64,
                        )
                    };
                    assert_eq!([dst[0], dst[a.len() + 1]], [sentinel; 2]);
                    if exceptional {
                        assert_eq!((result, frame.next), (1, 0));
                        continue;
                    }
                    let mut sum = 0.0f64;
                    for (i, &v) in a.iter().enumerate() {
                        let cell = v - std::hint::black_box(x[i / cols] * y[i % cols]);
                        assert_eq!(dst[i + 1], cell.to_bits());
                        sum += std::hint::black_box(cell * cell);
                    }
                    assert_eq!(result, sum.to_bits(), "{rows} x {cols}");
                    assert_eq!(frame.next, a.len() as u64);
                }
            }
        }
    }

    #[test]
    fn affine_map_cells_direct_dynamic''')
    return s
edit('codegen/numeric_map_dots/cells',cells)
def fold(s):
    s=sub(s,'    array: usize,\n    geometry: Geometry,','    input: u32,\n    array: usize,\n    geometry: Geometry,')
    s=sub(s,'                array: layout.slot(input.get()),','                input: input.get(),\n                array: layout.slot(input.get()),')
    s=sub(s,'impl Fold {\n    pub(super) fn covers_cursor', '''impl Fold {
    pub(super) fn covers_matrix(&self, value: u32, rows: u64, width: u64) -> bool {
        self.input == value
            && matches!(self.geometry, Geometry::RowMajor { columns } if columns == width)
            && rows.checked_mul(width) == Some(self.last)
    }

    pub(super) fn covers_cursor''')
    s=sub(s,'        kernel: FuncId,\n    ) {','''        kernel: FuncId,
        squares: Option<crate::native_artifact::program::codegen::numeric_phase_reductions::MapSquares>,
    ) {''')
    s=sub(s,'        let offset = b.ins().ishl_imm(index, 3);','''        // The producer starts at +0. A resumed cursor or any other seed
        // still needs the original ordered kernel (including a -0 seed).
        let cached = squares.map(|squares| {
            let valid = b.use_var(squares.valid);
            let first = b.ins().icmp_imm(IntCC::Equal, index, 0);
            let seed = words.read(b, self.sum);
            let positive_zero = b.ins().icmp_imm(IntCC::Equal, seed, 0);
            let whole = b.ins().icmp_imm(IntCC::Equal, length, self.last as i64);
            let ready = b.ins().band(valid, first);
            let ready = b.ins().band(ready, positive_zero);
            let ready = b.ins().band(ready, whole);
            let joined = b.create_block();
            let result = b.append_block_param(joined, types::F64);
            let ordinary = b.create_block();
            let sum = b.use_var(squares.sum);
            b.ins().brif(ready, joined, &[sum.into()], ordinary, &[]);
            b.switch_to_block(ordinary);
            (joined, result)
        });
        let offset = b.ins().ishl_imm(index, 3);''')
    s=sub(s,'        let result = b.inst_results(call)[0];\n        let result = b.ins().bitcast', '''        let result = b.inst_results(call)[0];
        let result = if let Some((joined, value)) = cached {
            b.ins().jump(joined, &[result.into()]);
            b.switch_to_block(joined);
            value
        } else {
            result
        };
        let result = b.ins().bitcast''')
    return s
edit('compact/ordered_square_folds',fold)
def collections(s):
    s=sub(s,'{CompactMapInput, CompactMapOutput, emit_compact_map}','{CompactMapInput, CompactMapOutput, MapSquares, emit_compact_map}')
    s=sub(s,'    row_major: Variable,\n    mask:', '    row_major: Variable,\n    squares: Option<MapSquares>,\n    mask:')
    s=sub(s,'                    row_major: variable(b, zero),\n                    mask,','                    row_major: variable(b, zero),\n                    squares: None,\n                    mask,')
    s=sub(s,'                    b.def_var(rectangle.row_major, zero);', '''                    b.def_var(rectangle.row_major, zero);
                    // The checked fallback can produce a different result on
                    // every invocation. Never carry a prior invocation's sum.
                    if let Some(squares) = rectangle.squares {
                        squares.reset(b);
                    }''')
    s=sub(s,'                current_rectangle,\n            }),','                current_rectangle,\n                squares: rectangle.squares,\n            }),')
    s=sub(s,'    /// The ordinary loop keeps its latch and replay path. Attempt the full','''    /// Pair a complete, immutable matrix value with its ordered consumer.
    /// The collection's sole finish must dominate the fold. Only the normal
    /// dense traversal publishes a sum. There is no pointer-based cache.
    pub(super) fn bind_squares(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        prepared: &PreparedNativeProgram,
        folds: &BTreeMap<usize, super::ordered_square_folds::Fold>,
    ) -> BTreeMap<usize, MapSquares> {
        use crate::native_artifact::program::prepare::numeric_maps::dots::CellProgram;
        let mut bound = BTreeMap::new();
        if folds.is_empty() {
            return bound;
        }
        let plan = prepared.plan();
        let facts = plan.facts();
        for region in &prepared.metadata().numeric_maps.regions {
            let Some(rect) = &mut self.rectangles[region.collection as usize] else { continue };
            let RectangleRows::Fixed(rows) = rect.rows else { continue };
            if rect.mask.is_some() || rect.row_reuse.is_some() || rect.literals.is_some()
                || region.transpose.is_some() || region.rectangle.is_none()
            {
                continue;
            }
            let Loop::Collection(generator) = &plan.iterations()[region.iteration as usize] else {
                continue;
            };
            let Some(end) = one_based_end(plan, generator) else { continue };
            let Some(columns) = plan.constants().iter().find_map(|c| {
                if c.value().get() == end && let mech_core::ValueData::U64(n) = c.constant().data() {
                    Some(*n)
                } else {
                    None
                }
            }) else { continue };
            let Ok([definition]) = facts.definition_sites(region.output) else { continue };
            let Some(site) = definition.site() else { continue };
            if !matches!(plan.blocks()[site as usize].action(),
                Action::CollectionFinish { collection } if *collection == region.collection)
            {
                continue;
            }
            for (&header, fold) in folds {
                if fold.covers_matrix(region.output, rows, columns)
                    && facts.strictly_dominates(site, header as u32) == Ok(true)
                    && CellProgram::derive(plan, region).is_some_and(|recipe| {
                        matches!(recipe.paths.as_slice(), [path] if path.predicates.is_empty())
                    })
                {
                    let state = *rect.squares.get_or_insert_with(|| MapSquares::declare(b));
                    bound.insert(header, state);
                }
            }
        }
        bound
    }

    /// The ordinary loop keeps its latch and replay path. Attempt the full''')
    return s
edit('compact/collections',collections)
def emit(s):
    s=sub(s,'        let first_rectangle_sites;\n','        let first_rectangle_sites;\n        let map_squares;\n')
    s=sub(s,'            row_generators = collections.row_generator_summary(prepared);','''            map_squares = if phases.is_empty() {
                collections.bind_squares(&mut b, prepared, &square_folds)
            } else {
                BTreeMap::new()
            };
            row_generators = collections.row_generator_summary(prepared);''')
    s=sub(s,'                    fold.emit(module, &mut b, &words, square_fold_function.expect("declared square fold"));','''                    fold.emit(
                        module, &mut b, &words, square_fold_function.expect("declared square fold"),
                        map_squares.get(&site).copied(),
                    );''')
    s=sub(s,'            if !square_folds.is_empty() {','''            if !map_squares.is_empty() {
                report["map_square_folds"] = serde_json::json!(map_squares.keys().collect::<Vec<_>>());
            }
            if !square_folds.is_empty() {''')
    return s
edit('compact/emit',emit)
out=Path(sys.argv[1])
out.write_text(''.join(''.join(unified_diff(a.splitlines(True),b.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))) for path,(a,b) in sorted(new.items())))
for p in sorted(new):print(p)
