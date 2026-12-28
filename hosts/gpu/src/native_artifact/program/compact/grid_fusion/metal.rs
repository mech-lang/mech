//! Opt-in offload for the same verified grid DAG. The native control entry
//! keeps ownership, range checks, error replay and non-grid operations.
use super::*;
use crate::native_artifact::compiler::offset;
use cranelift_codegen::ir::{StackSlotData, StackSlotKind};
use cranelift_module::{DataDescription, Module};
use std::fmt::Write;

fn eval(
    nodes: &[Node],
    i: usize,
    mut d: [i8; 3],
    code: &mut String,
    seen: &mut BTreeMap<(usize, [i8; 3]), usize>,
) -> usize {
    let key = (i, d);
    if let Some(&id) = seen.get(&key) {
        return id;
    }
    let expr = match nodes[i] {
        Node::Grid(_) => {
            let [x, y, z] = d;
            format!("g{i}[cell64(p,n,{x},{y},{z})]")
        }
        Node::Constant(_) | Node::Weight(..) => format!("args[{i}]"),
        Node::Shift(x, axis, delta) => {
            d[axis] += delta;
            return eval(nodes, x, d, code, seen);
        }
        Node::Check(x) => {
            let a = eval(nodes, x, d, code, seen);
            writeln!(code, "bad |= invalid64(v{a});").unwrap();
            format!("v{a}")
        }
        Node::Binary(op, x, y) => {
            let op = match op {
                Op::F64Add => "add64",
                Op::F64Sub => "sub64",
                Op::F64Mul => "mul64",
                _ => unreachable!(),
            };
            let a = eval(nodes, x, d, code, seen);
            let b = eval(nodes, y, d, code, seen);
            format!("{op}(v{a},v{b})")
        }
    };
    let id = seen.len();
    seen.insert(key, id);
    writeln!(code, "ulong v{id}={expr};").unwrap();
    id
}

impl Fusion {
    pub(super) fn offload<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        loaded: &BTreeMap<usize, Value>,
        n: Value,
        out: Value,
        decline: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let mut kernel = String::from(include_str!("../../../../array_aot/metal/binary64.metal"));
        kernel.push_str(
            r#"
inline uint axis64(uint i, int d, uint n) {
    int v=int(i)+d;
    return v < 0 ? uint(v+int(n)) : (v >= int(n) ? uint(v-int(n)) : uint(v));
}
inline uint cell64(uint3 p, uint n, int x, int y, int z) {
    return axis64(p.x,x,n)+n*(axis64(p.y,y,n)+n*axis64(p.z,z,n));
}
kernel void grid64(device ulong* dst [[buffer(0)]],device atomic_uint* fault [[buffer(1)]],
                   constant uint& n [[buffer(2)]],constant ulong* args [[buffer(3)]],
"#,
        );
        let mut grids = 0;
        let len = self.graph.nodes.len();
        let slot = b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            (len * 16) as u32,
            3,
        ));
        let zero = b.ins().iconst(types::I64, 0);
        for i in 0..len {
            let (tag, value) = match self.graph.nodes[i] {
                Node::Grid(_) => {
                    writeln!(
                        kernel,
                        "const device ulong* g{i} [[buffer({})]],",
                        4 + grids
                    )
                    .unwrap();
                    grids += 1;
                    (1, loaded[&i])
                }
                Node::Constant(_) | Node::Weight(..) => {
                    let scalar = b.ins().extractlane(loaded[&i], 0);
                    (0, b.ins().bitcast(types::I64, MemFlags::new(), scalar))
                }
                _ => (0, zero),
            };
            let tag = b.ins().iconst(types::I64, tag);
            b.ins().stack_store(tag, slot, offset(i)?);
            b.ins().stack_store(value, slot, offset(len + i)?);
        }
        kernel.push_str("uint3 p [[thread_position_in_grid]]) {\nbool bad = false;\n");
        let root = eval(
            &self.graph.nodes,
            self.root,
            [0; 3],
            &mut kernel,
            &mut BTreeMap::new(),
        );
        writeln!(kernel,"if (bad) atomic_store_explicit(fault,1u,memory_order_relaxed);\ndst[cell64(p,n,0,0,0)]=v{root};\n}}").unwrap();
        kernel.push('\0');
        let id = module
            .declare_anonymous_data(false, false)
            .map_err(backend)?;
        let mut data = DataDescription::new();
        data.define(kernel.into_bytes().into_boxed_slice());
        module.define_data(id, &data).map_err(backend)?;
        let gv = module.declare_data_in_func(id, b.func);
        let code = b.ins().global_value(types::I64, gv);
        let table = b.ins().stack_addr(types::I64, slot, 0);
        let size = b.ins().iconst(types::I64, len as i64);
        let function = arrays::declare_import(module, "mech_metal_grid64", 5, 1)?;
        let function = module.declare_func_in_func(function, b.func);
        let call = b.ins().call(function, &[code, table, size, n, out]);
        let status = b.inst_results(call)[0];
        // Arithmetic failure repeats the original checked visit for source
        // attribution. A device failure must never look like a GPU success.
        let ok = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, status, 1);
        guard(b, ok, error, INVALID);
        let valid = b.ins().icmp_imm(IntCC::Equal, status, 0);
        guard(b, valid, decline, INVALID);
        Ok(())
    }
}
