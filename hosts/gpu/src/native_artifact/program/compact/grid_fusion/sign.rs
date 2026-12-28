//! Prove that all uses of a value discard the sign of an FP64 zero.
//! Finite +, - and * preserve equality modulo that one bit, including
//! underflow. A square removes the distinction. Follow every path through
//! loop carriers and aggregate copies, and reject any unknown observation.
use super::*;
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeScalarAggregateAction as Aggregate,
};

pub(super) fn unobserved(
    plan: &Plan,
    actions: &[Recipe],
    layout: &Layout,
    flow: &Flow,
    result: u32,
) -> bool {
    // Values on cycles may flow back into a carrier. Reach a fixed point
    // on value ids, not a cutoff on the number of source iterations.
    let mut uses = vec![vec![]; plan.values().len()];
    for (site, inputs) in flow.uses.iter().enumerate() {
        for &id in inputs {
            uses[id as usize].push(site);
        }
    }
    // A later operation might see an infinite peer. In that case the
    // product of either zero with that peer is nonfinite. Require its
    // ordinary checked consumer before allowing any further propagation.
    let checked = |id: u32| {
        !flow.outputs.contains(&id)
            && uses[id as usize].iter().all(|&site| {
                if flow.skip_action[site] {
                    return false;
                }
                match (&actions[site], plan.blocks()[site].action()) {
                    (Recipe::FiniteMatrix { source, .. }, _) => source.get() == id,
                    (
                        _,
                        Action::Scalar(Scalar::Primitive {
                            op: Op::F64RequireFinite,
                            operands,
                            ..
                        }),
                    ) => matches!(operands.as_ref(),[x] if x.get()==id),
                    _ => false,
                }
            })
    };
    let mut seen = BTreeSet::new();
    let mut work = vec![result];
    while let Some(id) = work.pop() {
        if !seen.insert(id) {
            continue;
        }
        if flow.outputs.contains(&id) {
            return false;
        }
        for &site in &uses[id as usize] {
            let block = &plan.blocks()[site];
            let tested = match block.terminator() {
                Term::Scalar(Branch::Branch { condition, .. }) => condition.get() == id,
                Term::Scalar(Branch::LiteralBranch { left, right, .. }) => {
                    left.get() == id || right.get() == id
                }
                _ => false,
            };
            if flow.skip_action[site] || tested {
                return false;
            }
            match (&actions[site], block.action()) {
                (Recipe::Length { .. }, _)
                | (
                    Recipe::Aggregate(Aggregate::Observe {
                        ordinal: Some(_), ..
                    }),
                    _,
                ) => continue,
                (Recipe::Aggregate(Aggregate::Project { output, .. }), _)
                    if matches!(
                        layout.ty(output.get()).kind,
                        LayoutKind::Scalar { float: false, .. }
                    ) =>
                {
                    continue;
                }
                (
                    Recipe::Aggregate(
                        Aggregate::Copy { .. } | Aggregate::Pack { .. } | Aggregate::Project { .. },
                    ),
                    _,
                )
                | (Recipe::FiniteMatrix { .. }, _)
                | (
                    Recipe::Buffer {
                        operation: Primitive::MatrixHorizontal(_),
                        ..
                    },
                    _,
                ) => {}
                (Recipe::Read { source, .. }, _) if source.get() == id => {}
                (
                    Recipe::Numeric {
                        operation,
                        operands,
                        output,
                    },
                    _,
                ) => {
                    let Kernel::Elementwise(op @ (Op::F64Add | Op::F64Sub | Op::F64Mul)) =
                        operation.kernel
                    else {
                        return false;
                    };
                    if op == Op::F64Mul && matches!(operands.as_ref(),[a,b] if a==b) {
                        continue;
                    }
                    if !checked(output.get()) {
                        return false;
                    }
                }
                (
                    _,
                    Action::Scalar(Scalar::Primitive {
                        op: Op::F64RequireFinite,
                        ..
                    }),
                ) => {}
                (
                    _,
                    Action::Scalar(Scalar::Primitive {
                        op: Op::F64Add | Op::F64Sub | Op::F64Mul,
                        output,
                        ..
                    }),
                ) if checked(output.get()) => {}
                (_, Action::Initialize { iteration } | Action::Latch { iteration })
                    if matches!(plan.iterations()[*iteration as usize], Loop::Tail(_)) => {}
                (_, Action::CollectionPush { collection, .. }) => {
                    let c = &plan.collections()[*collection as usize];
                    if c.kind() != ComprehensionKind::Matrix {
                        return false;
                    }
                    work.push(c.output().get());
                    continue;
                }
                _ => return false,
            }
            if flow.defs[site].is_empty() {
                return false;
            }
            work.extend_from_slice(&flow.defs[site]);
        }
    }
    true
}

// A static hint to avoid producing versions for arbitrary inputs.
// Recheck the actual scalar in the emitted code before using the cut.
fn zero_field(plan: &Plan, actions: &[Recipe], id: u32, offset: usize, budget: &mut usize) -> bool {
    if *budget == 0 {
        return false;
    }
    *budget -= 1;
    let facts = plan.facts();
    let Ok(sites) = facts.definition_sites(id) else {
        return false;
    };
    if sites.is_empty() {
        return false;
    }
    sites.iter().all(|site| {
        let Some(site) = site.site() else {
            return offset==0 && plan.constants().iter().any(|lit|lit.value().get()==id &&
                matches!(lit.constant().data(),mech_core::ValueData::F64(v) if v.bits()<<1==0));
        };
        let Recipe::Aggregate(step) = &actions[site as usize] else {
            return false;
        };
        let (source, word) = match step {
            Aggregate::Copy { source, .. } => (source, offset),
            Aggregate::Project {
                source,
                offset: start,
                ..
            } => (source, start + offset),
            Aggregate::Pack { words, .. } => match words.get(offset) {
                Some(Word::Scalar(value)) => (value, 0),
                Some(Word::Field(value, i)) => (value, *i),
                _ => return false,
            },
            _ => return false,
        };
        zero_field(plan, actions, source.get(), word, budget)
    })
}

pub(super) struct Cut {
    pub graph: Graph,
    zeros: BTreeSet<usize>,
    required: BTreeSet<usize>,
    limit: i64,
}

impl Cut {
    pub(super) fn derive(
        f: &Fusion,
        plan: &Plan,
        actions: &[Recipe],
        layout: &Layout,
        flow: &Flow,
    ) -> Option<Self> {
        let nodes = &f.graph.nodes;
        let product = |mut j: usize| {
            while let Node::Check(child) = nodes[j] {
                j = child;
            }
            let Node::Binary(Op::F64Mul, x, y) = nodes[j] else {
                return None;
            };
            [x, y].into_iter().find(
                |&i| matches!(nodes[i],Node::Constant(id) if zero_field(plan,actions,id,0,&mut 32)),
            )
        };
        // Keep the original nodes, bound and all shape checks. Only
        // redirect consumers in the graph used after a successful proof.
        let mut graph = f.graph.clone();
        let mut source = (0..nodes.len()).collect::<Vec<_>>();
        let mut zeros = BTreeSet::new();
        let mut required = BTreeSet::new();
        for (i, &node) in nodes.iter().enumerate() {
            let Node::Binary(op @ (Op::F64Add | Op::F64Sub), a, c) = node else {
                continue;
            };
            let Some((zero, keep)) = product(c).map(|z| (z, a)).or_else(|| {
                if op == Op::F64Add {
                    product(a).map(|z| (z, c))
                } else {
                    None
                }
            }) else {
                continue;
            };
            required.insert(if keep == a { c } else { a });
            source[i] = source[keep];
            zeros.insert(zero);
        }
        if source[f.root] != f.root
            || zeros.is_empty()
            || !unobserved(plan, actions, layout, flow, f.result)
        {
            return None;
        }
        for node in &mut graph.nodes {
            match node {
                Node::Binary(_, a, b) => {
                    *a = source[*a];
                    *b = source[*b];
                }
                Node::Shift(x, ..) | Node::Check(x) => *x = source[*x],
                _ => {}
            }
        }
        // Find every original input to the omitted arithmetic, including
        // common operands that are also present in the surviving graph.
        for (i, &node) in nodes.iter().enumerate().rev() {
            if required.contains(&i) {
                match node {
                    Node::Check(x) | Node::Shift(x, ..) => {
                        required.insert(x);
                    }
                    Node::Binary(_, x, y) => {
                        required.extend([x, y]);
                    }
                    _ => {}
                }
            }
        }
        let limit = reuse::limit(nodes)?;
        Some(Self {
            graph,
            zeros,
            required,
            limit,
        })
    }
    pub(super) fn preflight(
        &self,
        b: &mut FunctionBuilder<'_>,
        loaded: &BTreeMap<usize, Value>,
        nodes: &[Node],
        count: Value,
        words: &Words,
        layout: &Layout,
        miss: Block,
    ) {
        // A fresh destination still checks its surviving root. Prove all
        // removed computations finite so none can hide a source error.
        let inputs = loaded
            .iter()
            .filter(|(i, _)| self.required.contains(i))
            .map(|(&i, &v)| (i, v))
            .collect();
        reuse::check_bounds(
            b,
            nodes,
            &inputs,
            count,
            self.limit,
            Some((words, layout)),
            miss,
        );
    }
    pub(super) fn guard(
        &self,
        b: &mut FunctionBuilder<'_>,
        loaded: &BTreeMap<usize, Value>,
        miss: Block,
    ) {
        for &i in &self.zeros {
            let scalar = b.ins().extractlane(loaded[&i], 0);
            let raw = b.ins().bitcast(types::I64, MemFlags::new(), scalar);
            let magnitude = b.ins().ishl_imm(raw, 1);
            let zero = b.ins().icmp_imm(IntCC::Equal, magnitude, 0);
            guard(b, zero, miss, INVALID);
        }
    }
}
