//! Consume a closed triangular map without building its dense matrix.
use super::super::{
    collections::MAX_RANGE_LENGTH,
    projection_transition::{region_boundary, stable_inputs},
    rectangular_span::{RectangleSpan, RowCount, jump},
};
use super::{
    ARRAY_OWNER, Arrays, Flow, Kernel, Layout, LayoutKind, Operation, OwnerFlow,
    PreparedNativeProgram, Recipe, Source, View, Words, arrays,
    numeric_product::{reflected, unit_upper},
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::compilation_inputs::CompilationInputs,
    compact_runtime::INVALID,
    compiler::{backend, compiled_stack_bytes, guard},
    program::{
        codegen::numeric_product_epilogues::CompactProductCell,
        prepare::{
            numeric_binary::Kind,
            numeric_maps::{
                Region,
                dots::{TriangleMap, TriangleStorage},
            },
            numeric_product_epilogues::{Candidate, Source as Operand, Step},
        },
    },
};
use cranelift_codegen::ir::{AbiParam, Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeScalarKind,
    NativeScalarOp::{self, F64Add, F64Div, F64Mul, F64Sub},
};
use std::collections::{BTreeMap, BTreeSet};

enum Form {
    UnitUpper {
        transposed: bool,
        scalar_first: bool,
    },
    Reflected {
        lower: bool,
        operations: Vec<(NativeScalarOp, [Operand; 2])>,
    },
}

impl Form {
    fn unit_upper(&self) -> bool {
        matches!(self, Self::UnitUpper { .. })
    }
}

pub(in crate::native_artifact::program::compact) struct TriangularProduct {
    map: RectangleSpan,
    pub exit: usize,
    final_site: usize,
    matrix: Source,
    right: Source,
    output: Source,
    geometry: Vec<Operation>,
    extras: Vec<(Source, bool)>,
    form: Form,
    fixed_columns: Option<usize>,
    retire: Vec<usize>,
}

impl TriangularProduct {
    /// A square left operand preserves both extents of the right operand.
    /// Require a return of the whole result with no intervening consumer.
    /// Every matrix read by this region must come from the original packet.
    pub(in crate::native_artifact::program::compact) fn terminal_reservation(
        &self,
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        layout: &Layout,
        offsets: &BTreeMap<usize, usize>,
        compiler: &CompilationInputs,
    ) -> Option<(arrays::ResultReservation, u64)> {
        let plan = prepared.plan();
        if !cfg!(all(target_arch = "aarch64", target_os = "macos"))
            || flow.outputs.as_slice() != [self.output.get()]
            || !flow.complete[self.exit]
            || !matches!(
                plan.blocks().get(self.exit)?.action(),
                Action::Scalar(Scalar::None)
            )
        {
            return None;
        }
        let mut matrices = [self.matrix, self.right].into_iter().chain(
            self.extras
                .iter()
                .filter_map(|&(id, scalar)| (!scalar).then_some(id)),
        );
        if !matrices.all(|id| {
            flow.inputs.contains(&id.get())
                && !flow.defs.iter().any(|defs| defs.contains(&id.get()))
        }) {
            return None;
        }
        let mut fields = 0u64;
        for &id in &flow.inputs {
            let ty = layout.ty(id);
            match &ty.kind {
                LayoutKind::Scalar { .. } => continue,
                LayoutKind::Array { element }
                    if ty.words == 6
                        && matches!(
                            element.kind,
                            LayoutKind::Scalar {
                                float: true,
                                bytes: 8,
                                ..
                            }
                        ) => {}
                _ => return None,
            }
            let slot = layout.slot(id);
            let at = *offsets.get(&slot)?;
            if offsets.get(&(slot + 1)) != Some(&(at + 1)) {
                return None;
            }
            fields |= 1u64.checked_shl(u32::try_from(at).ok()?)?;
        }
        let right = plan.inputs().iter().find(|p| p.value() == self.right)?;
        let [rows, columns] = compiler.matrix_shape(right.name())?;
        let bytes = rows.checked_mul(columns)?.checked_mul(8)?;
        Some((
            arrays::ResultReservation::for_bytes(usize::try_from(bytes).ok()?)?,
            fields,
        ))
    }

    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        compiler: &CompilationInputs,
        available: &impl Fn(usize) -> bool,
        can_resume: &impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let mut claimed = BTreeSet::new();
        prepared
            .metadata()
            .numeric_maps
            .regions
            .iter()
            .filter_map(|region| {
                let mut product = Self::derive(prepared, actions, layout, region, compiler)?;
                let sites = &product.map.sites;
                let entry = product.entry();
                let exit = product.exit;
                let ty = layout.ty(product.output.get());
                if !matches!(ty.kind, LayoutKind::Array { .. }) || ty.owners != [ARRAY_OWNER] {
                    return None;
                }
                let owner = layout.slot(product.output.get()) + ARRAY_OWNER;
                let inputs = [product.matrix.get(), product.right.get()]
                    .into_iter()
                    .chain(product.extras.iter().map(|(source, _)| source.get()))
                    .chain(product.map.ends)
                    .chain(product.map.declared_rows.and_then(|rows| match rows {
                        RowCount::Fixed(_) => None,
                        RowCount::InputElements(input) => Some(input.get()),
                    }))
                    .collect();
                if !can_resume(exit)
                    || !claimed.is_disjoint(sites)
                    || sites.iter().any(|&site| {
                        !available(site)
                            || prepared.plan().activation_boundary() == Some(site as u32)
                    })
                    || owners.live_at_entry(entry, owner)
                    || !region_boundary(&flow.successors, sites, entry, exit)
                    || !stable_inputs(
                        &flow.defs,
                        &flow.uses,
                        sites,
                        &inputs,
                        &BTreeSet::from([product.output.get()]),
                    )
                {
                    return None;
                }
                claimed.extend(sites);
                product.retire = owners.retire_bypass(entry, exit, &[owner]);
                Some(product)
            })
            .collect()
    }

    fn derive(
        prepared: &PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        region: &Region,
        compiler: &CompilationInputs,
    ) -> Option<Self> {
        let plan = prepared.plan();
        let triangle = TriangleMap::derive(plan, region)?;
        let operand = region.matrices.get(triangle.matrix)?;
        let Action::LibraryCall { operands, .. } =
            plan.blocks().get(operand.witness as usize)?.action()
        else {
            return None;
        };
        let matrix = *operands.first()?;
        if matrix.get() != operand.value {
            return None;
        }
        let mut map = RectangleSpan::derive(plan, region, None)?;
        let mut mapped = map.output;
        let mut next = map.exit;
        while !matches!(
            actions.get(next)?,
            Recipe::Numeric { operation, .. } if operation.kernel == Kernel::Product
        ) {
            if !map.sites.insert(next) {
                return None;
            }
            match plan.blocks().get(next)?.action() {
                Action::Scalar(Scalar::None) => {}
                Action::Scalar(Scalar::Copy { source, output }) if *source == mapped => {
                    let previous = plan.values().get(source.get() as usize)?;
                    let copied = plan.values().get(output.get() as usize)?;
                    if previous.schema() != copied.schema()
                        || previous.definition() != copied.definition()
                    {
                        return None;
                    }
                    mapped = *output;
                }
                _ => return None,
            }
            next = jump(plan, next)?;
        }
        let expression = prepared.metadata().numeric_binary.epilogue(next)?;
        let product = expression.nodes.first()?;
        if expression.parent.is_some()
            || product.kind != Kind::Product
            || expression
                .steps
                .iter()
                .any(|step| matches!(step, Step::ScalarOperand { .. }))
        {
            return None;
        }
        let [Operand::External(left), Operand::External(right)] = product.inputs else {
            return None;
        };
        if expression.external[left] != mapped {
            return None;
        }
        let right = expression.external[right];
        let (form, extras) = match triangle.storage {
            TriangleStorage::UnitUpper { transposed } => {
                let [_, scale] = expression.nodes.as_slice() else {
                    return None;
                };
                if scale.kind != Kind::Elementwise(F64Mul) {
                    return None;
                }
                let (scale_input, scalar_first) = match scale.inputs {
                    [Operand::External(input), Operand::Node(0)] => (input, true),
                    [Operand::Node(0), Operand::External(input)] => (input, false),
                    _ => return None,
                };
                let scale_input = expression.external[scale_input];
                if plan.values().get(scale_input.get() as usize)?.scalar_kind()
                    != Some(NativeScalarKind::F64)
                {
                    return None;
                }
                (
                    Form::UnitUpper {
                        transposed,
                        scalar_first,
                    },
                    vec![(scale_input, true)],
                )
            }
            TriangleStorage::Reflected { lower } => {
                Self::reflected_epilogue(expression, layout, lower)?
            }
        };
        let geometry = expression
            .nodes
            .iter()
            .enumerate()
            .map(|(at, node)| {
                let operation_kind = if at == 0 {
                    Kernel::Product
                } else if let Kind::Elementwise(op) = node.kind {
                    Kernel::Elementwise(op)
                } else {
                    return None;
                };
                match actions.get(node.site as usize)? {
                    Recipe::Numeric {
                        operation, output, ..
                    } if operation.kernel == operation_kind && *output == node.output => {
                        Some(*operation)
                    }
                    _ => None,
                }
            })
            .collect::<Option<Vec<_>>>()?;
        for step in &expression.steps {
            if !map.sites.insert(step.site() as usize) {
                return None;
            }
        }
        let fixed_columns = plan
            .inputs()
            .iter()
            .find(|input| input.value() == right)
            .and_then(|input| compiler.matrix_shape(input.name()))
            .and_then(|[_, columns]| usize::try_from(columns).ok())
            .filter(|&columns| unit_upper::fits_full_width(columns));
        Some(Self {
            map,
            exit: expression.resume as usize,
            final_site: expression.nodes.last()?.site as usize,
            matrix,
            right,
            output: expression.output,
            geometry,
            extras,
            form,
            fixed_columns,
            retire: Vec::new(),
        })
    }

    fn reflected_epilogue(
        expression: &Candidate,
        layout: &Layout,
        lower: bool,
    ) -> Option<(Form, Vec<(Source, bool)>)> {
        let mut extras = Vec::new();
        let mut operations = Vec::new();
        for (at, node) in expression.nodes.iter().enumerate().skip(1) {
            let Kind::Elementwise(op @ (F64Add | F64Sub | F64Mul | F64Div)) = node.kind else {
                return None;
            };
            let mut remap = |operand| match operand {
                Operand::Node(prior) if prior < at => Some(operand),
                Operand::Node(_) => None,
                Operand::External(index) => {
                    let source = *expression.external.get(index)?;
                    let float = |kind: &LayoutKind| {
                        matches!(
                            kind,
                            LayoutKind::Scalar {
                                bytes: 8,
                                float: true,
                                ..
                            }
                        )
                    };
                    let scalar = match &layout.ty(source.get()).kind {
                        kind if float(kind) => true,
                        LayoutKind::Array { element } if float(&element.kind) => false,
                        _ => return None,
                    };
                    let index = extras
                        .iter()
                        .position(|&(previous, _)| previous == source)
                        .unwrap_or_else(|| {
                            let index = extras.len();
                            extras.push((source, scalar));
                            index
                        });
                    Some(Operand::External(index))
                }
            };
            let [left, right] = node.inputs;
            operations.push((op, [remap(left)?, remap(right)?]));
        }
        Some((Form::Reflected { lower, operations }, extras))
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.map.entry
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        let mut summary = serde_json::json!({
            "entry":self.entry(),
            "exit":self.exit,
            "guarded_columns":self.fixed_columns,
        });
        match &self.form {
            Form::UnitUpper { transposed, .. } => summary["transposed"] = (*transposed).into(),
            Form::Reflected { lower, operations } => {
                summary["reflected_lower"] = (*lower).into();
                summary["pointwise"] = operations.len().into();
            }
        }
        summary
    }

    fn define_kernel<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
    ) -> Result<(FuncId, u64), NativeCompileError> {
        let mut context = module.make_context();
        let mut signature = module.make_signature();
        signature.params = vec![AbiParam::new(types::I64); 5 + self.extras.len()];
        let family = if self.form.unit_upper() {
            signature.returns = vec![AbiParam::new(types::I64)];
            "unit_upper"
        } else {
            "reflected_product"
        };
        let name = format!("{symbol}_{family}_{}", self.entry());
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
            match &self.form {
                Form::UnitUpper {
                    transposed,
                    scalar_first,
                } => {
                    let cancelled = b.create_block();
                    b.set_cold_block(cancelled);
                    let arguments = <[Value; 6]>::try_from(arguments).unwrap();
                    unit_upper::emit(
                        &mut b,
                        arguments,
                        *transposed,
                        *scalar_first,
                        self.fixed_columns,
                        done,
                        cancelled,
                    );
                    b.switch_to_block(done);
                    let success = b.ins().iconst(types::I64, 1);
                    b.ins().return_(&[success]);
                    b.switch_to_block(cancelled);
                    let failure = b.ins().iconst(types::I64, 0);
                    b.ins().return_(&[failure]);
                }
                Form::Reflected { lower, operations } => {
                    let (shape, extras) = arguments.split_at(5);
                    let leaves: Vec<_> = extras
                        .iter()
                        .copied()
                        .zip(self.extras.iter())
                        .map(|(value, &(_, scalar))| (value, scalar))
                        .collect();
                    let epilogue = CompactProductCell {
                        ops: operations,
                        inputs: &leaves,
                        transposed_left: false,
                    };
                    reflected::emit(
                        &mut b,
                        <[Value; 5]>::try_from(shape).unwrap(),
                        *lower,
                        self.fixed_columns,
                        &epilogue,
                        done,
                    );
                    b.switch_to_block(done);
                    b.ins().return_(&[]);
                }
            }
            b.seal_all_blocks();
            b.finalize();
        }
        module.define_function(id, &mut context).map_err(backend)?;
        let code = context
            .compiled_code()
            .ok_or_else(|| backend("missing product kernel"))?;
        Ok((id, compiled_stack_bytes(&code.buffer)?))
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
        packet: Value,
        reservation: Option<(arrays::ResultReservation, u64)>,
        after: Block,
        error: Block,
    ) -> Result<u64, NativeCompileError> {
        let inspect = b.create_block();
        let ordinary = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        b.ins().brif(unbounded, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        let left = View::read(b, words, layout, self.matrix, rejected)?;
        let right = View::read(b, words, layout, self.right, rejected)?;
        let rows = left.rows;
        let square = b.ins().icmp(IntCC::Equal, rows, left.columns);
        let aligned = b.ins().icmp(IntCC::Equal, rows, right.rows);
        let dimensions = b.ins().band(square, aligned);
        guard(b, dimensions, rejected, INVALID);
        for endpoint in self.map.ends {
            let endpoint = words.read(b, layout.slot(endpoint));
            let exact = b.ins().icmp(IntCC::Equal, endpoint, rows);
            guard(b, exact, rejected, INVALID);
        }
        if let Some(constraint) = self.map.declared_rows {
            let expected = match constraint {
                RowCount::Fixed(rows) => b.ins().iconst(types::I64, rows as i64),
                RowCount::InputElements(input) => words.read(b, layout.slot(input.get()) + 1),
            };
            let exact = b.ins().icmp(IntCC::Equal, rows, expected);
            guard(b, exact, rejected, INVALID);
        }
        let nonempty = b.ins().icmp_imm(IntCC::NotEqual, right.len, 0);
        let in_range = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            rows,
            MAX_RANGE_LENGTH as i64,
        );
        let present = b.ins().band(nonempty, in_range);
        guard(b, present, rejected, INVALID);
        let axes = [rows, right.columns];
        for operation in &self.geometry {
            operation.check_shape(b, axes, rejected);
        }
        let mut extras = Vec::with_capacity(self.extras.len());
        for &(source, scalar) in &self.extras {
            let value = if scalar {
                words.read(b, layout.slot(source.get()))
            } else {
                let view = View::read(b, words, layout, source, rejected)?;
                let same_rows = b.ins().icmp(IntCC::Equal, view.rows, rows);
                let same_columns = b.ins().icmp(IntCC::Equal, view.columns, right.columns);
                let exact = b.ins().band(same_rows, same_columns);
                guard(b, exact, rejected, INVALID);
                view.data
            };
            extras.push(value);
        }
        if let Some(width) = self.fixed_columns {
            let exact = b.ins().icmp_imm(IntCC::Equal, right.columns, width as i64);
            guard(b, exact, rejected, INVALID);
        } else if self.form.unit_upper() {
            unit_upper::guard_right(b, right.data, right.len, ordinary);
        }

        arrays.source(self.final_site);
        // A checked output arrives with its first reference. Ordinary scratch
        // starts with zero references and is retained only at publication.
        let mut result = if let Some((request, fields)) = reservation {
            let fields = b.ins().iconst(types::I64, fields as i64);
            arrays::allocate_checked_f64_output(
                module,
                b,
                request.allocator(),
                arrays.heap,
                right.len,
                rows,
                right.columns,
                [packet, fields],
                rejected,
            )?
            .to_vec()
        } else {
            let element = layout.ty(self.output.get()).element()?;
            arrays.allocate(b, right.len, element, false, rejected)?
        };
        let (kernel, stack) = self.define_kernel(module, symbol)?;
        let kernel = module.declare_func_in_func(kernel, b.func);
        let arguments: Vec<_> = [left.data, right.data, result[0], rows, right.columns]
            .into_iter()
            .chain(extras)
            .collect();
        let call = b.ins().call(kernel, &arguments);
        if self.form.unit_upper() && self.fixed_columns.is_some() {
            let ready = b.create_block();
            let discard = b.create_block();
            b.set_cold_block(discard);
            let valid = b.inst_results(call)[0];
            b.ins().brif(valid, ready, &[], discard, &[]);
            b.switch_to_block(discard);
            if reservation.is_some() {
                arrays.release(b, result[ARRAY_OWNER], error);
            } else {
                arrays.free_private(b, result[ARRAY_OWNER], error);
            }
            b.ins().jump(ordinary, &[]);
            b.switch_to_block(ready);
        }
        arrays.work(b, arrays::work_events::CELLS, |_| right.len);
        result[1] = right.len;
        [result[3], result[4]] = axes;
        if reservation.is_none() {
            arrays.retain(b, result[ARRAY_OWNER]);
        }
        arrays::write(words, b, layout.slot(self.output.get()), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(stack)
    }
}
