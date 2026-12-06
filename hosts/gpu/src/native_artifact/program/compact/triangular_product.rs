//! Consume a closed unit upper triangle without building its dense matrix.
use super::super::{
    collections::MAX_RANGE_LENGTH,
    projection_transition::{region_boundary, stable_inputs},
    rectangular_span::{RectangleSpan, RowCount, jump},
};
use super::{
    ARRAY_OWNER, Arrays, Flow, Kernel, Layout, LayoutKind, Operation, OwnerFlow,
    PreparedNativeProgram, Recipe, Source, View, Words, arrays, numeric_product::unit_upper,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::compilation_inputs::CompilationInputs,
    compact_runtime::INVALID,
    compiler::{backend, guard},
    program::prepare::{
        numeric_binary::Kind,
        numeric_maps::{Region, dots::UnitUpperTriangle},
        numeric_product_epilogues::{Source as Operand, Step},
    },
};
use cranelift_codegen::ir::{AbiParam, Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeScalarKind,
    NativeScalarOp::F64Mul,
};
use std::collections::BTreeSet;

pub(in crate::native_artifact::program::compact) struct TriangularProduct {
    map: RectangleSpan,
    pub exit: usize,
    scale_site: usize,
    matrix: Source,
    right: Source,
    scale: Source,
    output: Source,
    product: Operation,
    scaled: Operation,
    transposed: bool,
    scalar_first: bool,
    fixed_columns: Option<usize>,
    retire: Vec<usize>,
}

impl TriangularProduct {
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
                let mut product = Self::derive(prepared, actions, region, compiler)?;
                let sites = &product.map.sites;
                let entry = product.entry();
                let exit = product.exit;
                let ty = layout.ty(product.output.get());
                if !matches!(ty.kind, LayoutKind::Array { .. }) || ty.owners != [ARRAY_OWNER] {
                    return None;
                }
                let owner = layout.slot(product.output.get()) + ARRAY_OWNER;
                let inputs = [
                    product.matrix.get(),
                    product.right.get(),
                    product.scale.get(),
                ]
                .into_iter()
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
        region: &Region,
        compiler: &CompilationInputs,
    ) -> Option<Self> {
        let plan = prepared.plan();
        let triangle = UnitUpperTriangle::derive(plan, region)?;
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
        let mut upper = map.output;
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
                Action::Scalar(Scalar::Copy { source, output }) if *source == upper => {
                    let previous = plan.values().get(source.get() as usize)?;
                    let copied = plan.values().get(output.get() as usize)?;
                    if previous.schema() != copied.schema()
                        || previous.definition() != copied.definition()
                    {
                        return None;
                    }
                    upper = *output;
                }
                _ => return None,
            }
            next = jump(plan, next)?;
        }
        let expression = prepared.metadata().numeric_binary.epilogue(next)?;
        let [product, scale] = expression.nodes.as_slice() else {
            return None;
        };
        if expression.parent.is_some()
            || product.kind != Kind::Product
            || scale.kind != Kind::Elementwise(F64Mul)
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
        if expression.external[left] != upper {
            return None;
        }
        let right = expression.external[right];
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
        let operation = |site, value, kernel| match actions.get(site)? {
            Recipe::Numeric {
                operation, output, ..
            } if operation.kernel == kernel && *output == value => Some(*operation),
            _ => None,
        };
        let product_operation = operation(next, product.output, Kernel::Product)?;
        let scaled = operation(
            scale.site as usize,
            scale.output,
            Kernel::Elementwise(F64Mul),
        )?;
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
            scale_site: scale.site as usize,
            matrix,
            right,
            scale: scale_input,
            output: expression.output,
            product: product_operation,
            scaled,
            transposed: triangle.transposed,
            scalar_first,
            fixed_columns,
            retire: Vec::new(),
        })
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.map.entry
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "entry":self.entry(),
            "exit":self.exit,
            "transposed":self.transposed,
            "guarded_columns":self.fixed_columns,
        })
    }

    fn define_kernel<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
    ) -> Result<FuncId, NativeCompileError> {
        let mut context = module.make_context();
        let mut signature = module.make_signature();
        signature.params = vec![AbiParam::new(types::I64); 6];
        signature.returns = vec![AbiParam::new(types::I64)];
        let name = format!("{symbol}_unit_upper_{}", self.entry());
        let id = module
            .declare_function(&name, Linkage::Local, &signature)
            .map_err(backend)?;
        context.func.signature = signature;
        let mut builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let entry = b.create_block();
            let done = b.create_block();
            let cancelled = b.create_block();
            b.set_cold_block(cancelled);
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let arguments = <[Value; 6]>::try_from(b.block_params(entry)).unwrap();
            unit_upper::emit(
                &mut b,
                arguments,
                self.transposed,
                self.scalar_first,
                self.fixed_columns,
                done,
                cancelled,
            );
            b.switch_to_block(done);
            let success = b.ins().iconst(types::I64, 1);
            b.ins().return_(&[success]);
            b.switch_to_block(cancelled);
            let failed = b.ins().iconst(types::I64, 0);
            b.ins().return_(&[failed]);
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
        self.product.check_shape(b, axes, rejected);
        self.scaled.check_shape(b, axes, rejected);
        let scale = words.read(b, layout.slot(self.scale.get()));
        if let Some(width) = self.fixed_columns {
            let exact = b.ins().icmp_imm(IntCC::Equal, right.columns, width as i64);
            guard(b, exact, rejected, INVALID);
        } else {
            unit_upper::guard_right(b, right.data, right.len, ordinary);
        }

        arrays.source(self.scale_site);
        let element = layout.ty(self.output.get()).element()?;
        let mut result = arrays.allocate(b, right.len, element, false, rejected)?;
        let kernel = self.define_kernel(module, symbol)?;
        let kernel = module.declare_func_in_func(kernel, b.func);
        let arguments = [left.data, right.data, result[0], rows, right.columns, scale];
        let call = b.ins().call(kernel, &arguments);
        if self.fixed_columns.is_some() {
            let ready = b.create_block();
            let discard = b.create_block();
            b.set_cold_block(discard);
            let valid = b.inst_results(call)[0];
            b.ins().brif(valid, ready, &[], discard, &[]);
            b.switch_to_block(discard);
            arrays.free_private(b, result[ARRAY_OWNER], error);
            b.ins().jump(ordinary, &[]);
            b.switch_to_block(ready);
        }
        arrays.work(b, arrays::work_events::CELLS, |_| right.len);
        result[1] = right.len;
        [result[3], result[4]] = axes;
        arrays.retain(b, result[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(self.output.get()), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}
