//! Opt-in offload for the same verified grid DAG. The native control entry
//! keeps ownership, range checks, error replay and non-grid operations.
use super::*;
use crate::native_artifact::compiler::offset;
use cranelift_codegen::ir::{StackSlotData, StackSlotKind};
use cranelift_module::{DataDescription, Module};
use std::fmt::Write;

// Tags also specify the extent of every pointer at the Swift boundary.
#[derive(Clone, Copy)]
pub(super) enum Domain {
    Full,
    Planes,
    Update(u32),
    Select([i8; 3]),
    Expand([i8; 3]),
}

impl Domain {
    fn tag(self) -> i64 {
        match self {
            Self::Full => 1,
            Self::Planes | Self::Update(_) => 2,
            Self::Select(_) => 3,
            Self::Expand(_) => 4,
        }
    }
}

struct Shader<'a> {
    fusion: &'a Fusion,
    graph: &'a Graph,
    domain: Domain,
    next: usize,
    code: &'a mut String,
    // None is an exact positive zero introduced by the expansion.
    seen: BTreeMap<(usize, [i8; 3]), Option<usize>>,
}

impl Shader<'_> {
    fn name(id: Option<usize>) -> String {
        id.map_or_else(|| "0ul".into(), |i| format!("v{i}"))
    }

    fn eval(&mut self, i: usize, mut d: [i8; 3]) -> Option<usize> {
        let key = (i, d);
        if let Some(&prior) = self.seen.get(&key) {
            return prior;
        }
        let expr = match self.graph.nodes[i] {
            Node::Grid(id) => {
                if matches!(self.domain,Domain::Update(target) if id==target) {
                    // The reuse proof only admits an unshifted read in
                    // this lane. Bind it once, through the writable view.
                    assert_eq!(d, [0; 3]);
                    "dst[cell64(p,n,0,0,0)]".into()
                } else if let Domain::Expand(phase) = self.domain {
                    if d.map(|v| v.rem_euclid(2)) != phase {
                        return None;
                    }
                    let [x, y, z] = d.map(|v| v.div_euclid(2));
                    format!("g{i}[cell64(q,n/2,{x},{y},{z})]")
                } else {
                    let [x, y, z] = d;
                    format!("g{i}[cell64(p,n,{x},{y},{z})]")
                }
            }
            Node::Constant(_) | Node::Weight(..) => format!("args[{i}]"),
            Node::Shift(x, axis, delta) => {
                d[axis] += delta;
                return self.eval(x, d);
            }
            Node::Check(x) => {
                let a = self.eval(x, d);
                if self.fusion.checks.contains(&i)
                    && let Some(a) = a
                {
                    writeln!(self.code, "bad |= invalid64(v{a});").unwrap();
                }
                self.seen.insert(key, a);
                return a;
            }
            Node::Binary(op, x, y) => {
                let a = self.eval(x, d);
                let b = self.eval(y, d);
                // As in the vector emitter, all scalar factors have
                // passed the nonnegative finite check before expansion.
                let scalar =
                    |j| matches!(self.graph.nodes[j], Node::Constant(_) | Node::Weight(..));
                if (a.is_none() && b.is_none())
                    || (op == Op::F64Mul
                        && ((a.is_none() && scalar(y)) || (b.is_none() && scalar(x))))
                {
                    self.seen.insert(key, None);
                    return None;
                }
                if self.fusion.ignore_fill_sign && op == Op::F64Add && (a.is_none() || b.is_none())
                {
                    self.seen.insert(key, a.or(b));
                    return a.or(b);
                }
                let op = match op {
                    Op::F64Add => "add64",
                    Op::F64Sub => "sub64",
                    Op::F64Mul => "mul64",
                    _ => unreachable!(),
                };
                format!("{op}({},{})", Self::name(a), Self::name(b))
            }
        };
        let id = self.next;
        self.next += 1;
        self.seen.insert(key, Some(id));
        writeln!(self.code, "ulong v{id}={expr};").unwrap();
        Some(id)
    }

    fn store(&mut self, d: [i8; 3], at: &str) {
        let v = Self::name(self.eval(self.fusion.root, d));
        writeln!(self.code, "dst[{at}]={v};").unwrap();
        if matches!(self.domain, Domain::Planes | Domain::Update(_)) {
            writeln!(self.code, "high=max(high,uint(({v}>>52)&2047ul));").unwrap();
        }
    }

    fn body(&mut self) {
        self.code
            .push_str("uint3 q [[thread_position_in_grid]]) {\nbool bad = false;\n");
        match self.domain {
            Domain::Full => {
                self.code.push_str("uint3 p=q;\n");
                self.store([0; 3], "cell64(p,n,0,0,0)");
            }
            Domain::Planes | Domain::Update(_) => {
                // Seed the previous and current expressions at the start
                // of this slab. Preserve the original checks by enabling
                // the cut only when the output covers all upstream checks.
                let shared = if self.fusion.checks.len() == 1
                    && self.fusion.checks.contains(&self.fusion.root)
                {
                    emit::shared_planes(self.graph, self.fusion.root)
                } else {
                    vec![]
                };
                self.code
                    .push_str("uint high=0; uint3 p=uint3(q.xy,16u*q.z);\n");
                let mut banks = vec![];
                for i in shared {
                    let a = self.eval(i, [0, 0, -1]).unwrap();
                    let b = self.eval(i, [0, 0, 0]).unwrap();
                    banks.push((i, a, b));
                }
                // Keep the seed variables in scope, but no other
                // expression from the first plane can be reused.
                let mut aliases = BTreeMap::new();
                for &(i, a, b) in &banks {
                    aliases.insert((i, [0, 0, -1]), Some(a));
                    aliases.insert((i, [0, 0, 0]), Some(b));
                }
                self.seen = aliases;
                self.code.push_str("uint endZ=min(p.z+16u,n);\n#pragma clang loop unroll(disable)\nfor (;p.z<endZ;++p.z){\n");
                self.store([0; 3], "cell64(p,n,0,0,0)");
                let next: Vec<_> = banks
                    .iter()
                    .map(|&(i, _, _)| self.eval(i, [0, 0, 1]).unwrap())
                    .collect();
                for ((_, a, b), c) in banks.into_iter().zip(next) {
                    writeln!(self.code, "v{a}=v{b};v{b}=v{c};").unwrap();
                }
                // Mark an uncertain bound separately from a nonfinite
                // result. A single atomic per exceptional slab suffices.
                self.code.push_str("}\nif (high >= 1055u) atomic_fetch_or_explicit(fault,2u,memory_order_relaxed);\n");
            }
            Domain::Select([x, y, z]) => {
                writeln!(self.code, "uint3 p=2u*q+uint3({x},{y},{z});").unwrap();
                self.store([0; 3], "cell64(q,n/2,0,0,0)");
            }
            Domain::Expand(_) => {
                for z in 0..2 {
                    for y in 0..2 {
                        for x in 0..2 {
                            self.store([x, y, z], &format!("cell64(2u*q,n,{x},{y},{z})"));
                        }
                    }
                }
            }
        }
        self.code
            .push_str("if (bad) atomic_fetch_or_explicit(fault,1u,memory_order_relaxed);\n}\n");
    }
}

impl Fusion {
    pub(super) fn offload<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        graph: &Graph,
        loaded: &BTreeMap<usize, Value>,
        n: Value,
        out: Value,
        domain: Domain,
        decline: Block,
        error: Block,
    ) -> Result<Option<Value>, NativeCompileError> {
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
                Node::Grid(id) if matches!(domain, Domain::Update(target) if target==id) => {
                    (5, out)
                }
                Node::Grid(_) => {
                    writeln!(
                        kernel,
                        "const device ulong* g{i} [[buffer({})]],",
                        4 + grids
                    )
                    .unwrap();
                    grids += 1;
                    (domain.tag(), loaded[&i])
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
        Shader {
            fusion: self,
            graph,
            domain,
            code: &mut kernel,
            seen: BTreeMap::new(),
            next: 0,
        }
        .body();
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
        let mut ok = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, status, 1);
        let bound = if matches!(domain, Domain::Planes | Domain::Update(_)) {
            // A successful slab can additionally certify |result| < 2^32.
            // 1024 means "rescan" for all downstream finite preflights.
            let small = b.ins().icmp_imm(IntCC::Equal, status, 3);
            ok = b.ins().bor(ok, small);
            let tight = b.ins().iconst(types::I64, 32);
            let loose = b.ins().iconst(types::I64, 1024);
            Some(b.ins().select(small, tight, loose))
        } else {
            None
        };
        guard(b, ok, error, INVALID);
        let valid = b.ins().icmp_imm(IntCC::NotEqual, status, 1);
        guard(b, valid, decline, INVALID);
        Ok(bound)
    }
}
