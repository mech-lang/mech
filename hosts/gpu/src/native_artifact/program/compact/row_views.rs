//! Retained subrows of an internal floating-point array share its owner.
//! Only the owner's original base and capacity are used for release.
use super::super::flow::Flow;
use super::*;
use crate::native_artifact::program::prepare::numeric_maps::Region;
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;

pub(in crate::native_artifact::program::compact) struct Rows {
    enabled: Value,
    joins: Vec<usize>,
    slices: Vec<u32>,
}

impl Rows {
    pub(in crate::native_artifact::program::compact) fn derive<M: Module>(
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
        actions: &[Recipe],
        layout: &Layout,
        flow: &Flow,
        regions: &[Region],
    ) -> Result<Option<Self>, NativeCompileError> {
        // A shifted view is private to the closed entry. Keep ordinary
        // descriptors for returned arrays and backing-changing operations.
        if flow
            .outputs
            .iter()
            .any(|&id| !matches!(layout.ty(id).kind, LayoutKind::Scalar { .. }))
        {
            return Ok(None);
        }
        let f64_row = |id| {
            layout.ty(id).element().is_ok_and(|ty| {
                matches!(
                    ty.kind,
                    LayoutKind::Scalar {
                        float: true,
                        bytes: 8,
                        ..
                    }
                )
            })
        };
        let mut joins = Vec::new();
        for (i, action) in actions.iter().enumerate() {
            if let Recipe::Buffer {
                operation,
                operands,
                ..
            } = action
            {
                match operation {
                    P::MatrixHorizontal(2) if f64_row(operands[0].get()) && flow.can_revisit(i) => {
                        joins.push(i)
                    }
                    P::MatrixHorizontal(_) | P::MatrixConversion => (),
                    _ => return Ok(None),
                }
            }
        }
        let slices = regions
            .iter()
            .filter(|r| Self::slice(r).is_some() && f64_row(r.output))
            .map(|r| r.header)
            .collect::<Vec<_>>();
        if joins.is_empty() && slices.is_empty() {
            return Ok(None);
        }
        // Fixed workspaces preserve source reservations. The range map
        // entry also checks the same condition before using a subrow.
        let ordered = declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
        let ordered = module.declare_func_in_func(ordered, b.func);
        let call = b.ins().call(ordered, &[arrays.heap]);
        let flag = b.inst_results(call)[0];
        let enabled = b.ins().icmp_imm(IntCC::Equal, flag, 0);
        Ok(Some(Self {
            enabled,
            joins,
            slices,
        }))
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        serde_json::json!({"prepend_sites":self.joins,"slice_headers":self.slices})
    }

    pub(in crate::native_artifact::program::compact) fn source(&self, r: &Region) -> Option<u32> {
        self.slices.contains(&r.header).then(|| r.matrices[0].value)
    }

    fn slice(r: &Region) -> Option<u32> {
        // The only action must be a direct one-based read of the
        // generator value. Expressions and index arithmetic retain their map.
        let [read] = r.reads.as_slice() else {
            return None;
        };
        (r.range
            && r.output_width == 8
            && r.steps == [read.site]
            && read.output == r.result
            && read.indices == [r.element]
            && r.matrices.len() == 1
            && r.matrices[0].width == 8
            && r.rectangle.is_none()
            && r.reduction.is_none()
            && r.nested.is_empty())
        .then(|| r.matrices[0].value)
    }

    pub(in crate::native_artifact::program::compact) fn bind(
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        id: u32,
        view: [Value; 4],
        owner: Value,
        first: Value,
        count: Value,
        miss: Block,
    ) -> Vec<Value> {
        use crate::native_artifact::program::codegen::numeric_map::guard_matrix_view;
        let (cells, rows, _) = guard_matrix_view(
            b,
            plan.values()[id as usize].definition().body(),
            8,
            view,
            miss,
        );
        let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
        // A zero start wraps to MAX and fails the unsigned interval test.
        // Validate count first so the subtraction cannot admit a long row.
        let offset = b.ins().iadd_imm(first, -1);
        let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, count, cells);
        let available = b.ins().isub(cells, count);
        let within = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, offset, available);
        let owned = b.ins().icmp_imm(IntCC::NotEqual, owner, 0);
        let valid = b.ins().band(fits, within);
        let internal = b.ins().band(owned, row);
        let valid = b.ins().band(internal, valid);
        let ok = b.create_block();
        b.ins().brif(valid, ok, &[], miss, &[]);
        b.switch_to_block(ok);
        let bytes = b.ins().ishl_imm(offset, 3);
        let data = b.ins().iadd(view[0], bytes);
        vec![data, count, count, rows, count, owner]
    }

    pub(super) fn includes(&self, site: usize, element: &Type) -> bool {
        matches!(
            element.kind,
            LayoutKind::Scalar {
                float: true,
                bytes: 8,
                ..
            }
        ) && self.joins.contains(&site)
    }

    pub(super) fn join(
        &self,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
        left: &[Value],
        right: &[Value],
        length: Value,
        element: &Type,
        error: Block,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let inspect = b.create_block();
        let reserve = b.create_block();
        let exact = b.create_block();
        let copy = b.create_block();
        let finish = b.create_block();
        let destination = b.append_block_param(copy, types::I64);
        let owner = b.append_block_param(copy, types::I64);
        let start = b.append_block_param(finish, types::I64);
        let result_owner = b.append_block_param(finish, types::I64);
        let eligible = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            length,
            (isize::MAX / 16) as i64,
        );
        let enabled = b.ins().band(self.enabled, eligible);
        let left_bytes = b.ins().ishl_imm(left[1], 3);
        let right_bytes = b.ins().ishl_imm(right[1], 3);
        let try_owner = b.create_block();
        b.ins().brif(enabled, try_owner, &[], exact, &[]);
        b.switch_to_block(try_owner);
        b.ins().brif(right[5], inspect, &[], reserve, &[]);
        b.switch_to_block(inspect);
        // The row can start past its owner after a split or an earlier
        // prepend. Only a unique owner can have a dead prefix. In particular
        // a live view of that prefix prevents these stores.
        let refs = b.ins().load(types::I64, MemFlags::new(), right[5], 0);
        let unique = b.ins().icmp_imm(IntCC::Equal, refs, 1);
        let base = b
            .ins()
            .load(types::I64, MemFlags::new(), right[5], Owner::DATA_OFFSET);
        let headroom = b.ins().isub(right[0], base);
        let valid = b
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, right[0], base);
        let fits = b
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, headroom, left_bytes);
        let fits = b.ins().band(valid, fits);
        let reuse = b.ins().band(unique, fits);
        let dest = b.ins().isub(right[0], left_bytes);
        b.ins()
            .brif(reuse, finish, &[dest.into(), right[5].into()], reserve, &[]);
        b.switch_to_block(reserve);
        // Leave a bounded prefix ahead of the copied row for later prepends.
        // An allocation refusal retries the exact source reservation.
        // Reserve up to one quarter of the new length, capped at 64 MiB.
        let extra = b.ins().ushr_imm(length, 2);
        let limit = b.ins().iconst(types::I64, 8 * 1024 * 1024);
        let extra = b.ins().umin(extra, limit);
        let capacity = b.ins().iadd(length, extra);
        let decline = b.create_block();
        b.append_block_param(decline, types::I64);
        let fresh = arrays.allocate(b, capacity, element, false, decline)?;
        let offset = b.ins().ishl_imm(extra, 3);
        let address = b.ins().iadd(fresh[0], offset);
        b.ins().jump(copy, &[address.into(), fresh[5].into()]);
        b.switch_to_block(decline);
        b.ins().jump(exact, &[]);
        b.switch_to_block(exact);
        let fresh = arrays.allocate(b, length, element, false, error)?;
        b.ins().jump(copy, &[fresh[0].into(), fresh[5].into()]);
        b.switch_to_block(copy);
        let target = b.ins().iadd(destination, left_bytes);
        arrays.copy(b, target, right[0], right_bytes);
        b.ins().jump(finish, &[destination.into(), owner.into()]);
        b.switch_to_block(finish);
        arrays.copy(b, start, left[0], left_bytes);
        // Expose exactly the initialized suffix as the new row. The
        // owner retains the original allocation for accounting and release.
        let one = b.ins().iconst(types::I64, 1);
        Ok(vec![start, length, length, one, length, result_owner])
    }
}
