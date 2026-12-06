//! Materialize a source-proved row selection from private right products.
use super::super::{
    collections::{MAX_RANGE_LENGTH, one_based_end},
    projection_transition::{region_boundary, stable_inputs},
};
use super::{
    ARRAY_OWNER, Arrays, Flow, Kernel, Layout, LayoutKind, Operand, Operation, OwnerFlow,
    PreparedNativeProgram, Recipe, View, Words, arrays, cell_count, numeric_product,
};
use crate::native_artifact::{
    NativeCompileError,
    compact_runtime::INVALID,
    compiler::{backend, guard},
    program::{
        codegen::numeric_product_epilogues::CompactProductCell,
        prepare::{
            numeric_binary::Kind,
            numeric_maps::{Region, dots::RowSelection},
            numeric_product_epilogues::{Candidate, Source, Step},
        },
    },
};
use cranelift_codegen::ir::{AbiParam, Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeCollectionSource, NativeControlLoop as Loop, NativeIterationAction as Action,
    NativeIterationTerminator as Terminator, NativeMatchAction as Scalar,
    NativeMatchTerminator as Term, NativeMatchValue as Id, NativeProgramArtifactPlan as Plan,
    NativeProgramReadRole as Read, NativeScalarOp as Op,
};
use mech_engine::{ComprehensionKind, MatrixBlockRows};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
enum RowCount {
    Fixed(u64),
    InputElements(Id),
}

struct Selection {
    sites: BTreeSet<usize>,
    exit: usize,
    finish: usize,
    output: Id,
    unchanged: Id,
    ends: [u32; 2],
    declared_rows: Option<RowCount>,
    includes_diagonal: bool,
}

fn jump(plan: &Plan, site: usize) -> Option<usize> {
    let Terminator::Scalar(Term::Jump(next)) = plan.blocks().get(site)?.terminator() else {
        return None;
    };
    Some(next as usize)
}

impl Selection {
    fn derive(plan: &Plan, region: &Region, producer: &Candidate) -> Option<Self> {
        let rect = region.rectangle.as_ref()?;
        let row_selection = RowSelection::derive(plan, region)?;
        let [prefix, suffix] = [row_selection.prefix, row_selection.suffix];
        if !region.range
            || region.transpose.is_some()
            || producer.parent.is_some()
            || region.matrices.len() != 2
            || region.matrices[prefix].value != producer.output.get()
        {
            return None;
        }
        let read = region.reads.iter().find(|read| read.matrix == prefix)?;
        if plan.facts().read_roles(producer.output).ok()? != [Read::Action(read.site)] {
            return None;
        }
        let unchanged = match plan
            .blocks()
            .get(region.matrices[suffix].witness as usize)?
            .action()
        {
            Action::LibraryCall { operands, .. } => *operands.first()?,
            _ => return None,
        };
        if unchanged.get() != region.matrices[suffix].value {
            return None;
        }

        let Loop::Collection(outer) = plan.iterations().get(region.iteration as usize)? else {
            return None;
        };
        let Loop::Collection(inner) = plan.iterations().get(rect.inner_iteration as usize)? else {
            return None;
        };
        let ends = [one_based_end(plan, outer)?, one_based_end(plan, inner)?];
        let NativeCollectionSource::U64Range(range) = outer.source() else {
            return None;
        };
        let collection = plan.collections().get(region.collection as usize)?;
        let ComprehensionKind::MatrixHorizontalBlocks { rows } = collection.kind() else {
            return None;
        };
        let declared_rows = match rows {
            MatrixBlockRows::InferOrZero => None,
            MatrixBlockRows::Fixed(rows) => Some(RowCount::Fixed(rows)),
            MatrixBlockRows::InputMatrixElements { input } => Some(RowCount::InputElements(
                plan.inputs().get(input as usize)?.value(),
            )),
        };
        if outer.parent().is_some()
            || collection.parent_collection().is_some()
            || collection.output().get() != region.output
        {
            return None;
        }
        let mut sites: BTreeSet<usize> = region.sites.iter().map(|&site| site as usize).collect();
        let setup = [
            range.prepare() as usize,
            collection.begin() as usize,
            outer.initialize() as usize,
        ];
        let mut next = producer.resume as usize;
        while next != region.header as usize {
            if !sites.insert(next)
                || !(setup.contains(&next)
                    || matches!(
                        plan.blocks().get(next)?.action(),
                        Action::Scalar(Scalar::None)
                    ))
            {
                return None;
            }
            next = jump(plan, next)?;
        }
        if !setup.iter().all(|site| sites.contains(site)) {
            return None;
        }
        let finish = collection.finish() as usize;
        let mut next = region.exit as usize;
        while next != finish {
            if !sites.insert(next)
                || !matches!(
                    plan.blocks().get(next)?.action(),
                    Action::Scalar(Scalar::None)
                )
            {
                return None;
            }
            next = jump(plan, next)?;
        }
        sites.insert(finish);
        let exit = jump(plan, finish)?;
        Some(Self {
            sites,
            exit,
            finish,
            output: collection.output(),
            unchanged,
            ends,
            declared_rows,
            includes_diagonal: row_selection.includes_diagonal,
        })
    }
}

pub(in crate::native_artifact::program::compact) struct SelectedGram<'a> {
    source: &'a Candidate,
    selection: Selection,
    pub exit: usize,
    geometry: Vec<Operation>,
    roots: Vec<usize>,
    products: Vec<[usize; 2]>,
    operations: Vec<(Op, [Source; 2])>,
    peers: BTreeSet<usize>,
    retire: Vec<usize>,
}

impl<'a> SelectedGram<'a> {
    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        grams: &'a [Candidate],
        available: &impl Fn(usize) -> bool,
        can_resume: &impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let mut claimed = BTreeSet::new();
        let mut selected = Vec::new();
        for source in grams {
            let Some(mut plan) = Self::derive(prepared, actions, source) else {
                continue;
            };
            let output = plan.selection.output.get();
            let ty = layout.ty(output);
            if !matches!(ty.kind, LayoutKind::Array { .. }) || ty.owners != [ARRAY_OWNER] {
                continue;
            }
            let owner = layout.slot(output) + ARRAY_OWNER;
            let entry = plan.entry();
            let exit = plan.exit;
            let sites = &plan.selection.sites;
            let inputs = source
                .external
                .iter()
                .map(|value| value.get())
                .chain(plan.selection.ends)
                .chain([plan.selection.unchanged.get()])
                .chain(plan.selection.declared_rows.and_then(|rows| match rows {
                    RowCount::InputElements(input) => Some(input.get()),
                    RowCount::Fixed(_) => None,
                }))
                .collect();
            if !can_resume(exit)
                || !claimed.is_disjoint(sites)
                || sites.iter().any(|&site| {
                    !available(site) || prepared.plan().activation_boundary() == Some(site as u32)
                })
                || owners.live_at_entry(entry, owner)
                || !region_boundary(&flow.successors, sites, entry, exit)
                || !stable_inputs(
                    &flow.defs,
                    &flow.uses,
                    sites,
                    &inputs,
                    &BTreeSet::from([output]),
                )
            {
                continue;
            }
            plan.retire = owners.retire_bypass(entry, exit, &[owner]);
            claimed.extend(sites);
            selected.push(plan);
        }
        selected
    }

    fn derive(
        prepared: &PreparedNativeProgram,
        actions: &[Recipe],
        source: &'a Candidate,
    ) -> Option<Self> {
        if source.nodes.len() < 3
            || source
                .steps
                .iter()
                .any(|step| matches!(step, Step::ScalarOperand { .. }))
        {
            return None;
        }
        let mut values = vec![None; source.nodes.len()];
        let mut products = Vec::new();
        for (at, product) in source.nodes.iter().enumerate() {
            if product.kind != Kind::Product {
                continue;
            }
            let [Source::External(left), Source::Node(view)] = product.inputs else {
                return None;
            };
            let transpose = source.nodes.get(view)?;
            let Source::External(right) = transpose.inputs[0] else {
                return None;
            };
            if view >= at
                || !matches!(transpose.kind, Kind::Transpose { .. })
                || source
                    .scalars
                    .iter()
                    .any(|&(slot, _)| slot == left || slot == right)
            {
                return None;
            }
            values[at] = Some(products.len());
            products.push([left, right]);
        }
        match products.as_slice() {
            [[left, right]] if left == right => {}
            [_, _] => {}
            _ => return None,
        }
        let roots: Vec<_> = products
            .iter()
            .flatten()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        for product in &mut products {
            for operand in product {
                *operand = roots.binary_search(operand).ok()?;
            }
        }

        let plan = prepared.plan();
        let mut selection = prepared
            .metadata()
            .numeric_maps
            .regions
            .iter()
            .find_map(|region| Selection::derive(plan, region, source))?;
        selection
            .sites
            .extend(source.steps.iter().map(|step| step.site() as usize));
        let mut geometry = Vec::with_capacity(source.nodes.len());
        let mut peers = BTreeSet::new();
        let mut operations = Vec::new();
        for (at, node) in source.nodes.iter().enumerate() {
            let Recipe::Numeric {
                operation, output, ..
            } = actions.get(node.site as usize)?
            else {
                return None;
            };
            let kernel = match node.kind {
                Kind::Transpose { .. } => Kernel::Transpose,
                Kind::Product => Kernel::Product,
                Kind::Elementwise(op @ (Op::F64Add | Op::F64Sub | Op::F64Mul | Op::F64Div)) => {
                    let mut input = |operand| match operand {
                        Source::Node(node) if node < at => Some(Source::Node(values[node]?)),
                        Source::Node(_) => None,
                        Source::External(at) => {
                            peers.insert(at);
                            Some(operand)
                        }
                    };
                    let [left, right] = node.inputs;
                    operations.push((op, [input(left)?, input(right)?]));
                    values[at] = Some(products.len() + operations.len() - 1);
                    Kernel::Elementwise(op)
                }
                _ => return None,
            };
            if *output != node.output || kernel != operation.kernel {
                return None;
            }
            geometry.push(*operation);
        }
        if !matches!(geometry.last()?.kernel, Kernel::Elementwise(_)) {
            return None;
        }
        Some(Self {
            source,
            exit: selection.exit,
            selection,
            geometry,
            roots,
            products,
            operations,
            peers,
            retire: Vec::new(),
        })
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.source.entry as usize
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        let mut summary = serde_json::json!({
            "entry":self.entry(), "exit":self.exit, "pointwise":self.operations.len(),
            "includes_diagonal":self.selection.includes_diagonal,
        });
        if self.products.len() > 1 {
            summary["products"] = self.products.len().into();
        }
        summary
    }

    fn extra_inputs(&self) -> impl Iterator<Item = usize> + '_ {
        self.peers.iter().copied().filter(|at| {
            !self.roots.contains(at) && self.source.external[*at] != self.selection.unchanged
        })
    }

    fn define_kernel<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
        layout: &Layout,
    ) -> Result<FuncId, NativeCompileError> {
        let mut context = module.make_context();
        let mut signature = module.make_signature();
        signature.params =
            vec![AbiParam::new(types::I64); self.roots.len() + 4 + self.extra_inputs().count()];
        let family = if self.products.len() == 1 {
            "gram"
        } else {
            "row_products"
        };
        let name = format!("{symbol}_selected_{family}_{}", self.entry());
        let id = module
            .declare_function(&name, Linkage::Local, &signature)
            .map_err(backend)?;
        context.func.signature = signature;
        let mut builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let entry = b.create_block();
            let done = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let arguments = b.block_params(entry).to_vec();
            let (inputs, other) = arguments.split_at(self.roots.len());
            let [unchanged, output, rows, terms] = <[Value; 4]>::try_from(&other[..4]).unwrap();
            let zero = b.ins().iconst(types::I64, 0);
            let mut extras = other[4..].iter().copied();
            let leaves: Vec<_> = self
                .source
                .external
                .iter()
                .enumerate()
                .map(|(at, &source)| {
                    let value = if let Ok(root) = self.roots.binary_search(&at) {
                        inputs[root]
                    } else if source == self.selection.unchanged {
                        unchanged
                    } else if self.peers.contains(&at) {
                        extras.next().expect("proved Gram peer argument")
                    } else {
                        zero
                    };
                    let scalar = matches!(layout.ty(source.get()).kind, LayoutKind::Scalar { .. });
                    (value, scalar)
                })
                .collect();
            let epilogue = CompactProductCell {
                ops: &self.operations,
                inputs: &leaves,
                transposed_left: false,
            };
            numeric_product::gram::emit_selected_rows(
                &mut b,
                inputs,
                &self.products,
                unchanged,
                output,
                [rows, terms],
                self.selection.includes_diagonal,
                &epilogue,
                done,
            );
            b.switch_to_block(done);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
        }
        module.define_function(id, &mut context).map_err(backend)?;
        Ok(id)
    }

    pub(in crate::native_artifact::program::compact) fn emit<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        unbounded: Value,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let inspect = b.create_block();
        let ordinary = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        b.ins().brif(unbounded, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        let operands = self
            .source
            .external
            .iter()
            .map(|&source| Operand::read(b, words, layout, source, rejected))
            .collect::<Result<Vec<_>, _>>()?;
        let inputs = self
            .roots
            .iter()
            .map(|&root| match &operands[root] {
                Operand::Matrix(view) => Ok(view),
                Operand::Scalar(_) => Err(backend("selected product lost its typed matrix input")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let rows = inputs[0].rows;
        let terms = inputs[0].columns;
        for input in &inputs[1..] {
            let same_rows = b.ins().icmp(IntCC::Equal, input.rows, rows);
            let same_terms = b.ins().icmp(IntCC::Equal, input.columns, terms);
            let same_shape = b.ins().band(same_rows, same_terms);
            guard(b, same_shape, rejected, INVALID);
        }
        for endpoint in self.selection.ends {
            let endpoint = words.read(b, layout.slot(endpoint));
            let exact = b.ins().icmp(IntCC::Equal, endpoint, rows);
            guard(b, exact, rejected, INVALID);
        }
        if let Some(constraint) = self.selection.declared_rows {
            let expected = match constraint {
                RowCount::Fixed(rows) => b.ins().iconst(types::I64, rows as i64),
                RowCount::InputElements(input) => words.read(b, layout.slot(input.get()) + 1),
            };
            let exact = b.ins().icmp(IntCC::Equal, rows, expected);
            guard(b, exact, rejected, INVALID);
        }
        let nonempty = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
        let range = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            rows,
            MAX_RANGE_LENGTH as i64,
        );
        let present = b.ins().band(nonempty, range);
        guard(b, present, rejected, INVALID);
        let axes = [rows, rows];
        for op in &self.geometry {
            let shape = if op.kernel == Kernel::Transpose {
                [terms, rows]
            } else {
                axes
            };
            op.check_shape(b, shape, rejected);
        }
        let suffix = View::read(b, words, layout, self.selection.unchanged, rejected)?;
        for peer in std::iter::once(&suffix).chain(self.peers.iter().filter_map(|&at| {
            match &operands[at] {
                Operand::Matrix(view) => Some(view),
                Operand::Scalar(_) => None,
            }
        })) {
            let r = b.ins().icmp(IntCC::Equal, peer.rows, rows);
            let c = b.ins().icmp(IntCC::Equal, peer.columns, rows);
            let exact = b.ins().band(r, c);
            guard(b, exact, rejected, INVALID);
        }
        let count = cell_count(b, rows, rows, rejected);
        let fits = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            count,
            (isize::MAX / 8) as i64,
        );
        guard(b, fits, rejected, INVALID);
        arrays.source(self.selection.finish);
        let element = layout.ty(self.selection.output.get()).element()?;
        let mut result = arrays.allocate(b, count, element, false, rejected)?;
        let kernel = self.define_kernel(module, symbol, layout)?;
        let kernel = module.declare_func_in_func(kernel, b.func);
        let mut arguments: Vec<_> = inputs.iter().map(|input| input.data).collect();
        arguments.extend([suffix.data, result[0], rows, terms]);
        arguments.extend(self.extra_inputs().map(|at| match &operands[at] {
            Operand::Scalar(bits) => *bits,
            Operand::Matrix(view) => view.data,
        }));
        b.ins().call(kernel, &arguments);
        arrays.work(b, arrays::work_events::CELLS, |_| count);
        result[1] = count;
        [result[3], result[4]] = axes;
        arrays.retain(b, result[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(self.selection.output.get()), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}
