//! Concrete typed array operations. Calls are allocation, initialized copying
//! and final deallocation, never canonical binding or per-operation dispatch.
use super::checked_entry::{
    production_reads::{ReadAnchor, ReadOperands},
    production_scalar_stores::ScalarStores,
    production_spans::WritableSpan,
};
use super::{
    array_growth::{BackingResults, BackingSite, CapacityGrowth, GrowthSite},
    indexed_stores::{IndexedStore, IndexedStores},
    layout::{Layout, LayoutKind, Type},
    packed,
    recipes::Recipe,
};
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use crate::native_artifact::{
    NativeCompileError,
    compact_runtime::Owner,
    compiler::{backend, guard, offset},
};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{
    AbiParam, Block, FuncRef, Inst, InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind,
    Value, ValueDef, types,
};
use cranelift_frontend::FunctionBuilder;
use super::checked_entry::production_marks::Role as ProductionRole;
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{NativeCollectionPrimitive as P, NativeMatchValue as V};

pub(super) const BOUNDS: u64 = 0x19401;
const INVALID: u64 = 0x19403;

/// Capacity is a placement decision only. The allocation must still validate
/// the actual live length, input loans, registry and owner at the point of use.
#[derive(Clone, Copy)]
pub(super) struct ResultReservation {
    bytes: usize,
    capacity: usize,
    feature: Option<&'static str>,
}

impl ResultReservation {
    pub(super) fn for_bytes(bytes: usize) -> Option<Self> {
        use crate::native_artifact::compact_runtime::{
            INLINE_DENSE_RESULT_BYTES, INLINE_F64_CELLS, INLINE_WIDE_RESULT_BYTES,
        };
        let tiers = [
            (INLINE_F64_CELLS * size_of::<f64>(), None),
            (INLINE_WIDE_RESULT_BYTES, Some("compact-native-inline-wide")),
            (
                INLINE_DENSE_RESULT_BYTES,
                Some("compact-native-inline-dense-output"),
            ),
        ];
        let (capacity, feature) = tiers.into_iter().find(|&(n, _)| bytes > 0 && bytes <= n)?;
        Some(Self {
            bytes,
            capacity,
            feature,
        })
    }

    pub(super) fn allocator(self) -> &'static str {
        if self.capacity > crate::native_artifact::compact_runtime::INLINE_WIDE_RESULT_BYTES {
            "mech_compact_allocate_owned_dense_product_output"
        } else {
            "mech_compact_allocate_owned_row_product_output"
        }
    }

    pub(super) fn expands_default(self) -> bool {
        self.feature.is_some()
    }

    pub(super) fn summary(self) -> serde_json::Value {
        serde_json::json!({
            "result_bytes": self.bytes, "capacity_bytes": self.capacity,
            "runtime_feature": self.feature,
        })
    }
}

pub(super) enum CollectionCapacity {
    /// Every successful visit pushes one scalar and no visit can fail before that push.
    Exact(Value),
    /// A speculative reservation must preserve the ordinary growth and failure path.
    Hint(Value),
}

pub(super) struct CheckedAppend<'a> {
    pub site: u32,
    pub stores: &'a mut Vec<ScalarStores<[Value; 4]>>,
    pub writables: &'a mut Vec<WritableSpan<[Value; 7]>>,
}

pub(in crate::native_artifact) struct Arrays {
    allocate: FuncRef,
    writable: FuncRef,
    writable_scalar: Option<FuncRef>,
    inline_f64_writable: Option<(FuncRef, Vec<bool>)>,
    free: FuncRef,
    release_groups: Option<[FuncRef; 2]>,
    memmove: FuncRef,
    source: StackSlot,
    result: StackSlot,
    pub heap: Value,
    pub(super) capacity_growth: Option<CapacityGrowth>,
    indexed_stores: Option<IndexedStores>,
    pub(super) pack_le_stores: Option<super::le_scalar_stores::Packing>,
    retirement_observer: Option<FuncRef>,
    work_observer: Option<FuncRef>,
    source_site: std::cell::Cell<Option<u32>>,
    forward_view_geometry: bool,
    register_backing: bool,
}

pub(super) fn declare_import<M: Module>(
    module: &mut M,
    name: &str,
    parameters: usize,
    returns: usize,
) -> Result<FuncId, NativeCompileError> {
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); parameters];
    signature.returns = vec![AbiParam::new(types::I64); returns];
    module
        .declare_function(name, Linkage::Import, &signature)
        .map_err(backend)
}
/// Terminal F64 fields keep distinct descriptors and disjoint spans in
/// one reservation in the unobserved terminal entry.
pub(super) fn allocate_f64_output_pair<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    lengths: [Value; 2],
    heap: Value,
    error: Block,
) -> Result<[[Value; 6]; 2], NativeCompileError> {
    let alloc = declare_import(
        module,
        "mech_compact_allocate_owned_inline_f64_output_pair",
        3,
        1,
    )?;
    let alloc = module.declare_func_in_func(alloc, b.func);
    let call = b.ins().call(alloc, &[heap, lengths[0], lengths[1]]);
    let first = b.inst_results(call)[0];
    let allocated = b.ins().icmp_imm(IntCC::NotEqual, first, 0);
    // The caller replays allocation refusal in its original source order.
    guard(b, allocated, error, INVALID);
    let second = b.ins().iadd_imm(first, std::mem::size_of::<Owner>() as i64);
    let columns = b.ins().iconst(types::I64, 1);
    Ok(std::array::from_fn(|i| {
        let length = lengths[i];
        let owner = [first, second][i];
        let data = b
            .ins()
            .load(types::I64, MemFlags::new(), owner, Owner::DATA_OFFSET);
        [data, length, length, length, columns, owner]
    }))
}

/// Reserve an already owned F64 result. A miss replays the checked source.
pub(super) fn allocate_inline_f64_output<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    heap: Value,
    count: Value,
    rows: Value,
    columns: Value,
    error: Block,
) -> Result<[Value; 6], NativeCompileError> {
    let alloc = declare_import(
        module,
        "mech_compact_allocate_owned_inline_f64_output",
        2,
        2,
    )?;
    let alloc = module.declare_func_in_func(alloc, b.func);
    let call = b.ins().call(alloc, &[heap, count]);
    let (data, owner) = backing_result(b, call, error);
    Ok([data, count, count, rows, columns, owner])
}

fn success(b: &mut FunctionBuilder<'_>, status: Value, error: Block) {
    let next = b.create_block();
    b.ins().brif(status, error, &[status.into()], next, &[]);
    b.switch_to_block(next);
}
fn backing_result(b: &mut FunctionBuilder<'_>, call: Inst, error: Block) -> (Value, Value) {
    let [data, owner_or_status] = b.inst_results(call).try_into().expect("two backing words");
    let next = b.create_block();
    b.ins()
        .brif(data, next, &[], error, &[owner_or_status.into()]);
    b.switch_to_block(next);
    (data, owner_or_status)
}
fn checked_add(b: &mut FunctionBuilder<'_>, left: Value, right: Value, error: Block) -> Value {
    let (sum, overflow) = b.ins().uadd_overflow(left, right);
    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    guard(b, valid, error, 1);
    sum
}
pub(super) fn read(
    words: &Words,
    b: &mut FunctionBuilder<'_>,
    layout: &Layout,
    value: V,
) -> Vec<Value> {
    (0..layout.ty(value.get()).words)
        .map(|i| words.read(b, layout.slot(value.get()) + i))
        .collect()
}
pub(super) fn write(words: &Words, b: &mut FunctionBuilder<'_>, base: usize, values: &[Value]) {
    for (i, &value) in values.iter().enumerate() {
        words.write(b, base + i, value)
    }
}
pub(super) fn cell_ordinal(
    b: &mut FunctionBuilder<'_>,
    row: Value,
    column: Value,
    rows: Value,
    columns: Value,
    length: Value,
    error: Block,
) -> Value {
    use super::super::codegen::numeric_words::{one_based_cell, row_major_cell};
    let (position, valid) = one_based_cell(b, row, column, rows, columns);
    guard(b, valid, error, BOUNDS);
    // Shape and backing are admitted by the compact ABI before invoking the
    // linked entry. Keep the initialized length check at the native read or
    // write where a source-derived view changes.
    let ordinal = row_major_cell(b, position, columns);
    let initialized = b.ins().icmp(IntCC::UnsignedLessThan, ordinal, length);
    guard(b, initialized, error, BOUNDS);
    ordinal
}
fn row(b: &mut FunctionBuilder<'_>, view: &[Value], error: Block) {
    let valid = b.ins().icmp_imm(IntCC::Equal, view[3], 1);
    guard(b, valid, error, INVALID);
}
fn same_elements(left: &Type, right: &Type) -> Result<(), NativeCompileError> {
    if left != right {
        return Err(backend("compact array operation element layouts differ"));
    }
    Ok(())
}
fn unsigned(ty: &Type) -> Result<(), NativeCompileError> {
    match ty.kind {
        LayoutKind::Scalar {
            signed: false,
            float: false,
            ..
        } => Ok(()),
        _ => Err(backend(
            "compact sequence primitive requires the selected unsigned element family",
        )),
    }
}
fn integer_element(ty: &Type) -> bool {
    match &ty.kind {
        LayoutKind::Scalar { float: false, .. } => true,
        LayoutKind::Product(fields) => fields.iter().all(|f| integer_element(&f.ty)),
        _ => false,
    }
}
pub(super) struct ArrayImports {
    allocate: FuncId,
    writable: FuncId,
    writable_scalar: Option<FuncId>,
    free: FuncId,
    release_groups: Option<[FuncId; 2]>,
    memmove: FuncId,
    retirement_observer: Option<FuncId>,
    forward_view_geometry: bool,
    register_backing: bool,
}

impl ArrayImports {
    pub(super) fn declare<M: Module>(
        compiler_inputs: &CompilationInputs,
        module: &mut M,
        observe: bool,
    ) -> Result<Self, NativeCompileError> {
        let forward_view_geometry = compiler_inputs
            .var_os("MECH_COMPACT_FORWARD_VIEW_GEOMETRY")
            .is_some();
        let register_backing = forward_view_geometry
            && module.isa().default_call_conv() == cranelift_codegen::isa::CallConv::AppleAarch64
            && cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && compiler_inputs
                .var_os("MECH_COMPACT_REGISTER_BACKING")
                .is_some();
        let allocate = if register_backing {
            declare_import(module, "mech_compact_allocate_backing", 5, 2)?
        } else {
            declare_import(module, "mech_compact_allocate", 6, 1)?
        };
        let writable_scalar = if register_backing {
            Some(declare_import(
                module,
                "mech_compact_writable_scalar_backing",
                7,
                2,
            )?)
        } else if forward_view_geometry
            && compiler_inputs
                .var_os("MECH_COMPACT_PACK_WRITABLE_STORAGE")
                .is_some()
        {
            Some(declare_import(
                module,
                "mech_compact_writable_scalar",
                8,
                1,
            )?)
        } else {
            None
        };
        let release_groups = if !observe
            && compiler_inputs
                .var_os("MECH_COMPACT_GROUP_RETIREMENTS")
                .is_some()
        {
            Some([
                declare_import(module, "mech_compact_release_two", 3, 1)?,
                declare_import(module, "mech_compact_release_four", 5, 1)?,
            ])
        } else {
            None
        };
        Ok(Self {
            allocate,
            writable: declare_import(module, "mech_compact_writable", 7, 1)?,
            writable_scalar,
            free: declare_import(module, "mech_compact_free", 2, 1)?,
            release_groups,
            memmove: declare_import(module, "memmove", 3, 1)?,
            retirement_observer: if observe {
                Some(declare_import(module, "mech_compact_phase_observe", 3, 1)?)
            } else {
                None
            },
            forward_view_geometry,
            register_backing,
        })
    }
}

#[path = "../../compact_runtime/work_events.rs"]
pub(super) mod work_events;

impl Arrays {
    pub(super) fn source(&self, site: usize) {
        self.source_site
            .set(Some(u32::try_from(site).expect("canonical source site")));
    }
    pub(super) fn work(
        &self,
        b: &mut FunctionBuilder<'_>,
        kind: u8,
        amount: impl FnOnce(&mut FunctionBuilder<'_>) -> Value,
    ) {
        let _ = self.work_at(b, self.source_site.get(), kind, amount);
    }

    /// Select inline backing for updates to small, fixed-shape F64 vectors.
    pub(super) fn inline_small_f64_writes<M: Module>(
        &mut self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
        recipes: &[Recipe],
    ) -> Result<(), NativeCompileError> {
        use mech_core::{DimensionExpr, FloatWidth, SchemaBody};
        if !cfg!(all(target_arch = "aarch64", target_os = "macos"))
            || module.isa().default_call_conv() != cranelift_codegen::isa::CallConv::AppleAarch64
        {
            return Ok(());
        }
        let sites: Vec<_> = recipes
            .iter()
            .map(|recipe| {
                let Recipe::Buffer {
                    operation: P::MatrixCellReplace | P::MatrixIndexedReplace,
                    operands,
                    ..
                } = recipe
                else {
                    return false;
                };
                let Some(source) = operands.first() else {
                    return false;
                };
                let SchemaBody::Matrix {
                    element,
                    dimensions,
                } = plan.values()[source.get() as usize].definition().body()
                else {
                    return false;
                };
                let [DimensionExpr::Constant(rows), DimensionExpr::Constant(cols)] =
                    dimensions.as_ref()
                else {
                    return false;
                };
                let maximum = crate::native_artifact::compact_runtime::INLINE_F64_CELLS as u64;
                matches!(element.as_ref(), SchemaBody::FloatingPoint(FloatWidth::W64))
                    && (*rows == 1 || *cols == 1)
                    && rows
                        .checked_mul(*cols)
                        .is_some_and(|count| (1..=maximum).contains(&count))
            })
            .collect();
        if sites.iter().any(|&site| site) {
            let function = declare_import(module, "mech_compact_writable_inline_f64", 6, 2)?;
            self.inline_f64_writable = Some((module.declare_func_in_func(function, b.func), sites));
        }
        Ok(())
    }
    /// Attribute physical writes inside a private map to its canonical site.
    pub(in crate::native_artifact) fn map_stores(
        &self,
        b: &mut FunctionBuilder<'_>,
        site: usize,
        cells: i64,
    ) -> Option<Inst> {
        let source = Some(u32::try_from(site).expect("canonical source site"));
        self.work_at(b, source, work_events::CELLS, |b| {
            b.ins().iconst(types::I64, cells)
        })
    }

    /// Record successful scratch publication at the map site, even when
    /// the enclosing compact phase owns the destination bank.
    pub(in crate::native_artifact::program) fn masked_publication(
        &self,
        b: &mut FunctionBuilder<'_>,
        site: usize,
        selected: Value,
        partial: Value,
        cell_bytes: u8,
        full_bytes: u32,
    ) -> [Option<Inst>; 2] {
        let source = Some(u32::try_from(site).expect("canonical source site"));
        [
            self.work_at(b, source, work_events::CELLS, |_| selected),
            self.work_at(b, source, work_events::COPY, |b| {
                let selected_bytes = b.ins().imul_imm(selected, i64::from(cell_bytes));
                let all_bytes = b.ins().iconst(types::I64, i64::from(full_bytes));
                b.ins().select(partial, selected_bytes, all_bytes)
            }),
        ]
    }

    fn work_at(
        &self,
        b: &mut FunctionBuilder<'_>,
        source: Option<u32>,
        kind: u8,
        amount: impl FnOnce(&mut FunctionBuilder<'_>) -> Value,
    ) -> Option<Inst> {
        self.work_observer.map(|callback| {
            let event = work_events::encode(kind, source);
            let event = b.ins().iconst(types::I64, event as i64);
            let amount = amount(b);
            b.ins().call(callback, &[self.heap, event, amount])
        })
    }
    fn observe_backing(&self, b: &mut FunctionBuilder<'_>) {
        self.work(b, work_events::BACKING, |b| b.ins().iconst(types::I64, 0));
    }

    pub fn new<M: Module>(
        compiler_inputs: &CompilationInputs,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        heap: Value,
        observe: bool,
    ) -> Result<Self, NativeCompileError> {
        let imports = ArrayImports::declare(compiler_inputs, module, observe)?;
        let allocate = module.declare_func_in_func(imports.allocate, b.func);
        let writable_scalar = imports
            .writable_scalar
            .map(|id| module.declare_func_in_func(id, b.func));
        let release_groups = imports
            .release_groups
            .map(|ids| ids.map(|id| module.declare_func_in_func(id, b.func)));
        Ok(Self {
            allocate,
            writable: module.declare_func_in_func(imports.writable, b.func),
            writable_scalar,
            inline_f64_writable: None,
            free: module.declare_func_in_func(imports.free, b.func),
            release_groups,
            memmove: module.declare_func_in_func(imports.memmove, b.func),
            source: b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                48,
                3,
            )),
            result: b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                48,
                3,
            )),
            heap,
            capacity_growth: None,
            indexed_stores: None,
            pack_le_stores: None,
            forward_view_geometry: imports.forward_view_geometry,
            register_backing: imports.register_backing,
            source_site: std::cell::Cell::new(None),
            work_observer: imports
                .retirement_observer
                .filter(|_| compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_some())
                .map(|id| module.declare_func_in_func(id, b.func)),
            retirement_observer: imports
                .retirement_observer
                .map(|id| module.declare_func_in_func(id, b.func)),
        })
    }

    /// Keep the common sufficient-capacity test in each append. The rest of
    /// the capacity policy is identical for all power-of-two scalar strides.
    pub(super) fn share_capacity_growth<M: super::checked_entry::resources::ResourceModule>(
        &mut self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        preserve_registers: bool,
        combined_backing: Option<BackingResults>,
    ) -> Result<(), NativeCompileError> {
        self.capacity_growth = Some(CapacityGrowth::declare(
            module,
            b,
            preserve_registers,
            combined_backing.filter(|_| self.register_backing),
        )?);
        Ok(())
    }

    pub(super) fn share_indexed_stores<M: Module>(
        &mut self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        layout: &Layout,
        actions: &[Recipe],
        consuming: &[bool],
        outline_reuse: bool,
    ) -> Result<(), NativeCompileError> {
        if self.register_backing {
            self.indexed_stores = Some(IndexedStores::declare(
                module,
                b,
                layout,
                actions,
                consuming,
                outline_reuse,
            )?);
        }
        Ok(())
    }
    pub fn retain(&self, b: &mut FunctionBuilder<'_>, owner: Value) {
        self.retain_marked(b, owner, None);
    }
    pub(super) fn retain_checked(
        &self,
        b: &mut FunctionBuilder<'_>,
        owner: Value,
        scope: Option<u32>,
        accesses: &mut Vec<super::checked_entry::production_owner_access::OwnerAccess<Value>>,
    ) -> Result<(), NativeCompileError> {
        let instructions = self.retain_with_locations(b, owner, None);
        accesses.push(super::checked_entry::production_owner_access::OwnerAccess::retain(
            b.func, accesses.len(), scope, owner, instructions,
        )?);
        Ok(())
    }

    pub(super) fn retain_marked(&self, b: &mut FunctionBuilder<'_>, owner: Value, role: Option<ProductionRole>) {
        self.retain_with_locations(b, owner, role.map(|role| [role.location(0), role.location(1)]));
    }

    pub(super) fn retain_allocation(&self, b: &mut FunctionBuilder<'_>, owner: Value, allocation: cranelift_codegen::ir::SourceLoc) {
        use super::checked_entry::production_marks::AllocationOwner;
        let load = AllocationOwner::Refcount.location(allocation);
        let store = AllocationOwner::Adopt.location(allocation);
        self.retain_with_locations(b, owner, load.zip(store).map(|(load, store)| [load, store]));
    }

    pub(super) fn retain_publication(&self, b: &mut FunctionBuilder<'_>, owner: Value) -> [Inst; 2] {
        self.retain_with_locations(
            b, owner, Some([ProductionRole::Retain.location(0), ProductionRole::Retain.location(1)]),
        )
    }

    pub(super) fn retain_with_locations(
        &self,
        b: &mut FunctionBuilder<'_>,
        owner: Value,
        locations: Option<[cranelift_codegen::ir::SourceLoc; 2]>,
    ) -> [Inst; 2] {
        let yes = b.create_block();
        let done = b.create_block();
        b.ins().brif(owner, yes, &[], done, &[]);
        b.switch_to_block(yes);
        let refs = b.ins().load(types::I64, MemFlags::new(), owner, 0);
        let ValueDef::Result(load, 0) = b.func.dfg.value_def(refs) else {
            unreachable!("reference count load must have a result");
        };
        if let Some([location, _]) = locations {
            b.func.set_srcloc(load, location);
        }
        let refs = b.ins().iadd_imm(refs, 1);
        let store = b.ins().store(MemFlags::new(), refs, owner, 0);
        if let Some([_, location]) = locations {
            b.func.set_srcloc(store, location);
        }
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        [load, store]
    }
    /// Private scratch has no language-value reference. Its concrete heap
    /// registration owns it until this explicit release or invocation cleanup.
    pub(super) fn free_private(&self, b: &mut FunctionBuilder<'_>, owner: Value, error: Block) {
        let present = b.create_block();
        let done = b.create_block();
        b.ins().brif(owner, present, &[], done, &[]);
        b.switch_to_block(present);
        self.observe_backing(b);
        let call = b.ins().call(self.free, &[self.heap, owner]);
        let status = b.inst_results(call)[0];
        success(b, status, error);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }
    pub fn release(&self, b: &mut FunctionBuilder<'_>, owner: Value, error: Block) {
        self.release_owner(b, owner, error, None);
    }
    fn release_owner(
        &self,
        b: &mut FunctionBuilder<'_>,
        owner: Value,
        error: Block,
        locations: Option<[cranelift_codegen::ir::SourceLoc; 3]>,
    ) -> ([Inst; 3], Inst) {
        let yes = b.create_block();
        let deallocate = b.create_block();
        let done = b.create_block();
        let guard = b.ins().brif(owner, yes, &[], done, &[]);
        b.switch_to_block(yes);
        let refs = b.ins().load(types::I64, MemFlags::new(), owner, 0);
        let ValueDef::Result(load, 0) = b.func.dfg.value_def(refs) else {
            unreachable!("reference count load must have a result");
        };
        if let Some([location, ..]) = locations {
            b.func.set_srcloc(load, location);
        }
        let refs = b.ins().iadd_imm(refs, -1);
        let store = b.ins().store(MemFlags::new(), refs, owner, 0);
        if let Some([_, location, _]) = locations {
            b.func.set_srcloc(store, location);
        }
        b.ins().brif(refs, done, &[], deallocate, &[]);
        b.switch_to_block(deallocate);
        self.observe_backing(b);
        let call = b.ins().call(self.free, &[self.heap, owner]);
        if let Some([.., location]) = locations {
            b.func.set_srcloc(call, location);
        }
        let status = b.inst_results(call)[0];
        success(b, status, error);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        ([load, store, call], guard)
    }
    pub(super) fn retire_span_owner(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        slot: usize,
        error: Block,
        locations: [cranelift_codegen::ir::SourceLoc; 3],
    ) -> [Inst; 3] {
        let zero = b.ins().iconst(types::I64, 0);
        let owner = words.read(b, slot);
        words.write(b, slot, zero);
        self.release_owner(b, owner, error, Some(locations)).0
    }

    pub(super) fn retire_checked(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        slots: &[usize],
        error: Block,
        site: Option<(u32, Option<u32>)>,
        ledger: &mut Vec<super::checked_entry::production_retirement::Retirement<Value>>,
    ) -> Result<(), NativeCompileError> {
        let Some(site) = site else {
            self.retire(b, words, slots, error);
            return Ok(());
        };
        let group_size = if self.release_groups.is_some() { 4 } else { 1 };
        for group in slots.chunks(group_size) {
            let zero = b.ins().iconst(types::I64, 0);
            let mut owners = [zero; 4];
            for (owner, &slot) in owners.iter_mut().zip(group) {
                *owner = words.read(b, slot);
                words.write(b, slot, zero);
            }
            if let Some(functions) = self.release_groups.filter(|_| group.len() > 1) {
                let (call, guard) = self.release_group(b, functions, owners, group.len(), error);
                let count = if group.len() == 2 { 2 } else { 4 };
                ledger.push(super::checked_entry::production_retirement::Retirement::group(
                    b.func, ledger.len(), site, &owners[..count], call, guard,
                )?);
            } else {
                self.release_checked(b, owners[0], error, site, ledger)?;
            }
        }
        Ok(())
    }

    pub(super) fn release_checked(
        &self,
        b: &mut FunctionBuilder<'_>,
        owner: Value,
        error: Block,
        (source, scope): (u32, Option<u32>),
        ledger: &mut Vec<super::checked_entry::production_retirement::Retirement<Value>>,
    ) -> Result<(), NativeCompileError> {
        use super::checked_entry::{invalid, production_marks, production_retirement::Retirement};
        let id = u32::try_from(ledger.len()).map_err(|_| invalid("retirement identity overflows"))?;
        let markers = production_marks::retirement(id)
            .ok_or_else(|| invalid("retirement identity exceeds the production range"))?;
        let ([load, store, call], guard) = self.release_owner(b, owner, error, Some(markers));
        ledger.push(Retirement {
            id, source, scope, word: owner, group: Vec::new(),
            inline: [Some(load), Some(store)], call, guard: Some(guard),
        });
        Ok(())
    }

    pub fn retire(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        slots: &[usize],
        error: Block,
    ) {
        let _ = self.retire_at_publication(b, words, slots, error, false);
    }
    pub(super) fn retire_at_publication(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        slots: &[usize],
        error: Block,
        mark: bool,
    ) -> Option<(Value, [Inst; 3])> {
        let mut selected = None;
        for (ordinal, group) in slots.chunks(if self.release_groups.is_some() { 4 } else { 1 }).enumerate() {
            let zero = b.ins().iconst(types::I64, 0);
            let mut owners = [zero; 4];
            for (owner, &slot) in owners.iter_mut().zip(group) {
                *owner = words.read(b, slot);
                words.write(b, slot, zero);
            }
            if let Some([two, four]) = self.release_groups.filter(|_| group.len() > 1) {
                self.release_group(b, [two, four], owners, group.len(), error);
            } else {
                let locations = mark.then(|| {
                    core::array::from_fn(|event| ProductionRole::Release.location(ordinal * 3 + event))
                });
                let (instructions, _) = self.release_owner(b, owners[0], error, locations);
                if mark && slots.len() == 1 {
                    selected = Some((owners[0], instructions));
                }
            }
        }
        selected
    }
    fn release_group(
        &self,
        b: &mut FunctionBuilder<'_>,
        [two, four]: [FuncRef; 2],
        owners: [Value; 4],
        count: usize,
        error: Block,
    ) -> (Inst, Inst) {
        let any = owners[..count].iter().copied().reduce(|a, c| b.ins().bor(a, c))
            .expect("at least two retirements");
        let present = b.create_block();
        let done = b.create_block();
        let guard = b.ins().brif(any, present, &[], done, &[]);
        b.switch_to_block(present);
        let [a, c, d, e] = owners;
        let call = if count == 2 {
            b.ins().call(two, &[self.heap, a, c])
        } else {
            b.ins().call(four, &[self.heap, a, c, d, e])
        };
        let status = b.inst_results(call)[0];
        success(b, status, error);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        (call, guard)
    }

    fn result(
        &self,
        b: &mut FunctionBuilder<'_>,
        geometry: Option<[Value; 3]>,
        capacity: Option<Value>,
    ) -> Vec<Value> {
        (0..6)
            .map(|i| {
                let known = match i {
                    1 => geometry.map(|lanes| lanes[0]),
                    2 => capacity,
                    3 => geometry.map(|lanes| lanes[1]),
                    4 => geometry.map(|lanes| lanes[2]),
                    _ => None,
                };
                known.unwrap_or_else(|| b.ins().stack_load(types::I64, self.result, (i * 8) as i32))
            })
            .collect()
    }
    pub(super) fn allocate(
        &self,
        b: &mut FunctionBuilder<'_>,
        capacity: Value,
        element: &Type,
        zeroed: bool,
        error: Block,
    ) -> Result<Vec<Value>, NativeCompileError> {
        self.allocate_aligned(b, capacity, element, element.packed_align, zeroed, error)
    }

    pub(super) fn allocate_aligned(
        &self,
        b: &mut FunctionBuilder<'_>,
        capacity: Value,
        element: &Type,
        minimum_alignment: usize,
        zeroed: bool,
        error: Block,
    ) -> Result<Vec<Value>, NativeCompileError> {
        self.allocate_marked(b, capacity, element, minimum_alignment, zeroed, error, None)
            .map(|(view, _)| view)
    }

    pub(super) fn allocate_marked(
        &self,
        b: &mut FunctionBuilder<'_>,
        capacity: Value,
        element: &Type,
        minimum_alignment: usize,
        zeroed: bool,
        error: Block,
        mark: Option<cranelift_codegen::ir::SourceLoc>,
    ) -> Result<(Vec<Value>, Inst), NativeCompileError> {
        let stride = element
            .packed_bytes
            .ok_or_else(|| backend("compact allocator requires a fixed element stride"))?;
        let stride = b.ins().iconst(types::I64, stride as i64);
        let alignment = element.packed_align.max(minimum_alignment);
        let align = b.ins().iconst(types::I64, alignment as i64);
        self.observe_backing(b);
        let zeroed = b.ins().iconst(types::I64, i64::from(zeroed));
        if self.register_backing {
            let call = b
                .ins()
                .call(self.allocate, &[self.heap, capacity, stride, align, zeroed]);
            if let Some(mark) = mark {
                b.func.set_srcloc(call, mark);
            }
            let (data, owner) = backing_result(b, call, error);
            let zero = b.ins().iconst(types::I64, 0);
            let one = b.ins().iconst(types::I64, 1);
            return Ok((vec![data, zero, capacity, one, zero, owner], call));
        }
        let out = b.ins().stack_addr(types::I64, self.result, 0);
        let call = b.ins().call(
            self.allocate,
            &[self.heap, capacity, stride, align, zeroed, out],
        );
        if let Some(mark) = mark {
            b.func.set_srcloc(call, mark);
        }
        let status = b.inst_results(call)[0];
        success(b, status, error);
        let geometry = self.forward_view_geometry.then(|| {
            // Successful allocation starts with an empty row, including
            // when the requested capacity is zero.
            let zero = b.ins().iconst(types::I64, 0);
            let one = b.ins().iconst(types::I64, 1);
            [zero, one, zero]
        });
        let result = self.result(b, geometry, self.forward_view_geometry.then_some(capacity));
        if let Some(location) = mark.and_then(|allocation| super::checked_entry::production_marks::AllocationOwner::Packet.location(allocation)) {
            mark_value(b, result[5], location);
        }
        Ok((result, call))
    }

    /// Reserve two unpublished banks with independent owner records.
    pub(super) fn allocate_private_f64_pair<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        lengths: [Value; 2],
        error: Block,
    ) -> Result<[[Value; 2]; 2], NativeCompileError> {
        let alloc = declare_import(module, "mech_compact_allocate_f64_output_pair", 4, 1)?;
        let alloc = module.declare_func_in_func(alloc, b.func);
        let result = b.ins().stack_addr(types::I64, self.result, 0);
        let call = b
            .ins()
            .call(alloc, &[self.heap, lengths[0], lengths[1], result]);
        let status = b.inst_results(call)[0];
        success(b, status, error);
        Ok(std::array::from_fn(|index| {
            let offset = (index * 16) as i32;
            [
                b.ins().stack_load(types::I64, self.result, offset),
                b.ins().stack_load(types::I64, self.result, offset + 8),
            ]
        }))
    }

    pub(super) fn observes_source_work(&self) -> bool {
        self.work_observer.is_some()
    }

    /// Keep three positive result spans and their independent owners in one block.
    pub(super) fn allocate_f64_output_group<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        lengths: [Value; 3],
        inputs: [Value; 3],
        sites: [usize; 3],
        error: Block,
    ) -> Result<[[Value; 2]; 3], NativeCompileError> {
        if self.work_observer.is_none()
            && cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().default_call_conv() == cranelift_codegen::isa::CallConv::AppleAarch64
        {
            let alloc = declare_import(
                module,
                "mech_compact_allocate_inline_f64_output_group",
                7,
                1,
            )?;
            let alloc = module.declare_func_in_func(alloc, b.func);
            let [left, center, right] = lengths;
            let [left_input, center_input, right_input] = inputs;
            let call = b.ins().call(
                alloc,
                &[
                    self.heap,
                    left,
                    center,
                    right,
                    left_input,
                    center_input,
                    right_input,
                ],
            );
            let first = b.inst_results(call)[0];
            let allocated = b.ins().icmp_imm(IntCC::NotEqual, first, 0);
            guard(b, allocated, error, INVALID);
            return Ok(std::array::from_fn(|i| {
                let owner = b
                    .ins()
                    .iadd_imm(first, (i * std::mem::size_of::<Owner>()) as i64);
                let data = b
                    .ins()
                    .load(types::I64, MemFlags::new(), owner, Owner::DATA_OFFSET);
                [data, owner]
            }));
        }
        // Observed entries keep the existing source allocation attribution.
        let alloc = declare_import(module, "mech_compact_allocate_f64_output_group", 5, 1)?;
        let alloc = module.declare_func_in_func(alloc, b.func);
        for site in sites {
            self.source(site);
            self.observe_backing(b);
        }
        let output = b.ins().stack_addr(types::I64, self.result, 0);
        let call = b.ins().call(
            alloc,
            &[self.heap, lengths[0], lengths[1], lengths[2], output],
        );
        let status = b.inst_results(call)[0];
        success(b, status, error);
        Ok(std::array::from_fn(|i| {
            let at = (i * 16) as i32;
            [
                b.ins().stack_load(types::I64, self.result, at),
                b.ins().stack_load(types::I64, self.result, at + 8),
            ]
        }))
    }

    /// Move a dead array's exclusive backing to a result of the same capacity.
    /// The caller proves that its traversal completes all conflicting reads
    /// before each write and cannot fail after it begins writing.
    pub(super) fn last_use_destination(
        &self,
        b: &mut FunctionBuilder<'_>,
        source: &[Value],
        capacity: Value,
        element: &Type,
        eligible: Option<Value>,
        error: Block,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let inspect = b.create_block();
        let allocate = b.create_block();
        let done = b.create_block();
        b.append_block_param(done, types::I64);
        b.append_block_param(done, types::I64);
        let owner = source[5];
        let present = b.ins().icmp_imm(IntCC::NotEqual, owner, 0);
        let capacity_matches = b.ins().icmp(IntCC::Equal, source[2], capacity);
        let mut can_inspect = b.ins().band(present, capacity_matches);
        if let Some(eligible) = eligible {
            can_inspect = b.ins().band(can_inspect, eligible);
        }
        b.ins().brif(can_inspect, inspect, &[], allocate, &[]);
        b.switch_to_block(inspect);
        let references = b.ins().load(types::I64, MemFlags::new(), owner, 0);
        let exclusive = b.ins().icmp_imm(IntCC::Equal, references, 1);
        b.ins().brif(
            exclusive,
            done,
            &[source[0].into(), owner.into()],
            allocate,
            &[],
        );
        b.switch_to_block(allocate);
        let fresh = self.allocate(b, capacity, element, false, error)?;
        b.ins().jump(done, &[fresh[0].into(), fresh[5].into()]);
        b.switch_to_block(done);
        let data = b.block_params(done)[0];
        let owner = b.block_params(done)[1];
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        Ok(vec![data, zero, capacity, one, zero, owner])
    }
    pub(super) fn writable(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        consume: bool,
        minimum: Value,
        element: &Type,
        error: Block,
    ) -> Result<Vec<Value>, NativeCompileError> {
        self.writable_backing(b, view, consume, minimum, element, error, None, None, None)
            .map(|(view, _, _)| view)
    }

    fn writable_recorded(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        consume: bool,
        minimum: Value,
        element: &Type,
        error: Block,
        site: Option<u32>,
        writables: &mut Vec<WritableSpan<[Value; 7]>>,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let Some(site) = site else {
            return self.writable(b, view, consume, minimum, element, error);
        };
        let marker = super::checked_entry::production_marks::span_writable(site)
            .ok_or_else(|| backend("production writable exceeds its native marker range"))?;
        let (out, call, uniqueness) =
            self.writable_backing(b, view, consume, minimum, element, error, None, None, Some(marker))?;
        let row = view.try_into().map_err(|_| backend("production writable requires a current row"))?;
        let width = u8::try_from(element.packed_bytes.expect("writable element width"))
            .map_err(|_| backend("production writable element width overflows"))?;
        writables.push(WritableSpan::capture(
            marker, call, row, minimum, width, consume, element.packed_align, uniqueness,
        )?);
        Ok(out)
    }

    fn writable_backing(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        consume: bool,
        minimum: Value,
        element: &Type,
        error: Block,
        indexed: Option<IndexedStore>,
        inline: Option<FuncRef>,
        mark: Option<cranelift_codegen::ir::SourceLoc>,
    ) -> Result<(Vec<Value>, Inst, Option<Inst>), NativeCompileError> {
        let source_block = b.current_block().unwrap();
        let done = b.create_block();
        for _ in 0..6 {
            b.append_block_param(done, types::I64);
        }
        let fallback = b.create_block();
        let inspect = consume.then(|| b.create_block());
        let mut uniqueness_load = None;
        let fits = if let Some(inspect) =
            inspect.filter(|_| indexed.is_none_or(|site| !site.outline_reuse))
        {
            b.ins().brif(view[5], inspect, &[], fallback, &[]);
            b.switch_to_block(inspect);
            let references = b.ins().load(types::I64, MemFlags::new(), view[5], 0);
            if let Some(marker) = mark {
                let ValueDef::Result(load, 0) = b.func.dfg.value_def(references) else {
                    unreachable!("writable count has a load result");
                };
                let location = super::checked_entry::production_marks::span_uniqueness(marker)
                    .ok_or_else(|| backend("writable span has no uniqueness marker"))?;
                b.func.set_srcloc(load, location);
                uniqueness_load = Some(load);
            }
            let unique = b.ins().icmp_imm(IntCC::Equal, references, 1);
            let fits = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, minimum, view[2]);
            let reuse = b.ins().band(unique, fits);
            b.ins().brif(
                reuse,
                done,
                &view.iter().copied().map(Into::into).collect::<Vec<_>>(),
                fallback,
                &[],
            );
            let ValueDef::Result(fits, _) = b.func.dfg.value_def(fits) else {
                unreachable!("scalar capacity comparison")
            };
            Some(fits)
        } else {
            b.ins().jump(fallback, &[]);
            None
        };
        b.switch_to_block(fallback);
        let stride = element
            .packed_bytes
            .ok_or_else(|| backend("compact writable backing requires a fixed element stride"))?;
        let scalar = self.writable_scalar.filter(|_| {
            matches!(element.kind, LayoutKind::Scalar { .. })
                && element.packed_align == stride
                && matches!(stride, 1 | 2 | 4 | 8)
        });
        self.observe_backing(b);
        let call = if let Some(store) = indexed {
            debug_assert!(
                consume && minimum == view[2] && self.register_backing && scalar.is_some()
            );
            b.ins().call(
                store.helper,
                &[
                    self.heap,
                    view[0],
                    view[1],
                    view[2],
                    view[5],
                    store.offset,
                    store.value,
                ],
            )
        } else if let Some(inline) = inline {
            debug_assert_eq!(minimum, view[2]);
            let consume = b.ins().iconst(types::I64, i64::from(consume));
            b.ins().call(
                inline,
                &[self.heap, view[0], view[1], view[2], view[5], consume],
            )
        } else if let Some(scalar) = scalar {
            let layout = b
                .ins()
                .iconst(types::I64, 2 * stride as i64 + i64::from(consume));
            let mut arguments = vec![
                self.heap, view[0], view[1], view[2], view[5], minimum, layout,
            ];
            if !self.register_backing {
                arguments.push(b.ins().stack_addr(types::I64, self.result, 0));
            }
            b.ins().call(scalar, &arguments)
        } else {
            let out = b.ins().stack_addr(types::I64, self.result, 0);
            let stride = b.ins().iconst(types::I64, stride as i64);
            let align = b.ins().iconst(types::I64, element.packed_align as i64);
            let consume = b.ins().iconst(types::I64, i64::from(consume));
            for (i, &value) in view.iter().enumerate() {
                b.ins().stack_store(value, self.source, (i * 8) as i32);
            }
            let source = b.ins().stack_addr(types::I64, self.source, 0);
            b.ins().call(
                self.writable,
                &[self.heap, source, consume, minimum, stride, align, out],
            )
        };
        if let Some(mark) = mark {
            b.func.set_srcloc(call, mark);
        }
        // Both the reused and copied writable views retain this geometry.
        let geometry = self
            .forward_view_geometry
            .then_some([view[1], view[3], view[4]]);
        // Successful writable backing has capacity max(old capacity, minimum)
        // and a valid source has length at most capacity.
        let capacity = (self.forward_view_geometry && (minimum == view[1] || minimum == view[2]))
            .then_some(view[2]);
        let result = if inline.is_some() {
            let (data, owner) = backing_result(b, call, error);
            vec![data, view[1], view[2], view[3], view[4], owner]
        } else if self.register_backing && scalar.is_some() {
            let (data, owner) = backing_result(b, call, error);
            let capacity = capacity.unwrap_or_else(|| b.ins().umax(view[2], minimum));
            if let Some(growth) = &self.capacity_growth
                && capacity != view[2]
                && let ValueDef::Result(capacity, _) = b.func.dfg.value_def(capacity)
            {
                growth.record_backing(
                    b,
                    source_block,
                    minimum,
                    view[2],
                    stride,
                    error,
                    BackingSite {
                        call,
                        fits,
                        capacity,
                        fallback,
                        consume,
                    },
                );
            }
            vec![data, view[1], capacity, view[3], view[4], owner]
        } else {
            let status = b.inst_results(call)[0];
            success(b, status, error);
            self.result(b, geometry, capacity)
        };
        b.ins().jump(
            indexed.map_or(done, |store| store.finish),
            &result.iter().copied().map(Into::into).collect::<Vec<_>>(),
        );
        b.switch_to_block(done);
        Ok((b.block_params(done).to_vec(), call, uniqueness_load))
    }
    pub(in crate::native_artifact) fn grow_numeric(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        width: u8,
        error: Block,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let integer = match width {
            1 => mech_core::IntegerWidth::W8,
            2 => mech_core::IntegerWidth::W16,
            4 => mech_core::IntegerWidth::W32,
            8 => mech_core::IntegerWidth::W64,
            _ => {
                return Err(backend(
                    "compact numeric growth requires an unsigned element",
                ));
            }
        };
        let element = Type::derive(&mech_core::SchemaBody::UnsignedInteger(integer))?;
        let one = b.ins().iconst(types::I64, 1);
        let needed = checked_add(b, view[1], one, error);
        let capacity = self.grown_capacity(b, view[2], needed, width as usize, error);
        let result = self.writable(b, view, true, capacity, &element, error)?;
        // The phase owns the unique caller reference during this synchronous
        // call. Establish the replacement before releasing its previous owner.
        self.retain(b, result[5]);
        self.release(b, view[5], error);
        Ok(result)
    }
    pub fn copy(
        &self,
        b: &mut FunctionBuilder<'_>,
        destination: Value,
        source: Value,
        bytes: Value,
    ) -> cranelift_codegen::ir::Inst {
        let yes = b.create_block();
        let done = b.create_block();
        b.ins().brif(bytes, yes, &[], done, &[]);
        b.switch_to_block(yes);
        let copy = b.ins().call(self.memmove, &[destination, source, bytes]);
        self.work(b, work_events::COPY, |_| bytes);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        copy
    }
    pub(super) fn grown_capacity(
        &self,
        b: &mut FunctionBuilder<'_>,
        capacity: Value,
        needed: Value,
        width: usize,
        error: Block,
    ) -> Value {
        let enough = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, needed, capacity);
        let grow = b.create_block();
        let done = b.create_block();
        b.append_block_param(done, types::I64);
        let choose_growth = b.ins().brif(enough, done, &[capacity.into()], grow, &[]);
        b.switch_to_block(grow);
        let initial = b.create_block();
        let nonzero = b.create_block();
        let grown = b.create_block();
        b.append_block_param(grown, types::I64);
        let branch = b.ins().brif(capacity, nonzero, &[], initial, &[]);
        if let Some(growth) = self
            .capacity_growth
            .as_ref()
            .filter(|_| matches!(width, 1 | 2 | 4 | 8))
        {
            growth.record(GrowthSite {
                choose_growth,
                enough,
                growth: branch,
                capacity,
                needed,
                shift: width.trailing_zeros(),
                done,
                error,
            });
        }
        b.switch_to_block(initial);
        let first = b.ins().iconst(types::I64, (64 / width) as i64);
        b.ins().jump(grown, &[first.into()]);
        b.switch_to_block(nonzero);
        let small = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, capacity, (4096 / width) as i64);
        let large = b.ins().icmp_imm(
            IntCC::UnsignedGreaterThan,
            capacity,
            (131072 / width) as i64,
        );
        let double = b.ins().bor(small, large);
        let twice = b.create_block();
        let middle = b.create_block();
        b.ins().brif(double, twice, &[], middle, &[]);
        b.switch_to_block(twice);
        let n = checked_add(b, capacity, capacity, error);
        b.ins().jump(grown, &[n.into()]);
        b.switch_to_block(middle);
        let twice = checked_add(b, capacity, capacity, error);
        let triple = checked_add(b, twice, capacity, error);
        let one = b.ins().iconst(types::I64, 1);
        let rounded = checked_add(b, triple, one, error);
        let n = b.ins().ushr_imm(rounded, 1);
        b.ins().jump(grown, &[n.into()]);
        b.switch_to_block(grown);
        let growth = b.block_params(grown)[0];
        let capacity = b.ins().umax(growth, needed);
        b.ins().jump(done, &[capacity.into()]);
        b.switch_to_block(done);
        b.block_params(done)[0]
    }
    fn append_values(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        values: &[Value],
        element: &Type,
        consume: bool,
        error: Block,
        checked: Option<CheckedAppend<'_>>,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let one = b.ins().iconst(types::I64, 1);
        let length = checked_add(b, view[1], one, error);
        let capacity =
            self.grown_capacity(b, view[2], length, element.packed_bytes.unwrap(), error);
        self.append_at_capacity(b, view, values, element, consume, length, capacity, error, checked)
    }
    fn append_at_capacity(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        values: &[Value],
        element: &Type,
        consume: bool,
        length: Value,
        capacity: Value,
        error: Block,
        checked: Option<CheckedAppend<'_>>,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let (mut out, checked) = if let Some(checked) = checked {
            let out = self.writable_recorded(
                b, view, consume, capacity, element, error, Some(checked.site), checked.writables,
            )?;
            (out, Some((checked.site, checked.stores)))
        } else {
            (self.writable(b, view, consume, capacity, element, error)?, None)
        };
        let bytes = b
            .ins()
            .imul_imm(view[1], element.packed_bytes.unwrap() as i64);
        let address = b.ins().iadd(out[0], bytes);
        let first = b.func.dfg.num_insts();
        packed::store(b, address, element, values)?;
        let one = b.ins().iconst(types::I64, 1);
        if let Some((site, stores)) = checked {
            let [value] = *values else {
                return Err(backend("certified append does not have one scalar"));
            };
            let finish = b.current_block().expect("scalar append block");
            let end = b.func.dfg.num_insts();
            let width = u8::try_from(element.packed_bytes.unwrap()).map_err(backend)?;
            let write = if width == 1 {
                ScalarStores::capture(b.func, site, [out[0], view[1], value, one], first..end, finish, None)?
            } else {
                ScalarStores::capture_replacement(b.func, site, [out[0], bytes, value, one], first..end, finish, width, false)?
            };
            stores.push(write);
        }
        out[1] = length;
        out[3] = one;
        out[4] = length;
        Ok(out)
    }
    pub(super) fn append_collection(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        values: &[Value],
        element: &Type,
        error: Block,
        checked: Option<CheckedAppend<'_>>,
        reservation: Option<CollectionCapacity>,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let one = b.ins().iconst(types::I64, 1);
        let length = checked_add(b, view[1], one, error);
        if let Some(CollectionCapacity::Exact(count)) = reservation {
            // The proof belongs to the source traversal. Both entry paths
            // can use it even when only one records checked stores.
            // Never request less than this write needs. Allocation still checks
            // width, layout, remaining ownership and the caller's byte limit.
            let capacity = b.ins().umax(count, length);
            return self.append_at_capacity(
                b, view, values, element, true, length, capacity, error, checked,
            );
        }
        let Some(CollectionCapacity::Hint(count)) = reservation else {
            return self.append_growing(b, view, values, element, length, error, checked);
        };
        let first = b.ins().icmp_imm(IntCC::Equal, view[2], 0);
        let large_enough = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, count, 4);
        let representable = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            count,
            (isize::MAX / 8) as i64,
        );
        let first = b.ins().band(first, large_enough);
        let suitable = b.ins().band(first, representable);
        let eager = b.create_block();
        let decline = b.create_block();
        let ordinary = b.create_block();
        let done = b.create_block();
        b.set_cold_block(decline);
        b.append_block_param(decline, types::I64);
        for _ in 0..6 {
            b.append_block_param(done, types::I64);
        }
        b.ins().brif(suitable, eager, &[], ordinary, &[]);
        b.switch_to_block(eager);
        // Use the final capacity of the ordinary doubling policy. Allocate
        // only at the first actual yield. A failed optional allocation leaves
        // the empty builder able to use its original four-element allocation.
        let prior = b.ins().iadd_imm(count, -1);
        let leading = b.ins().clz(prior);
        let width = b.ins().iconst(types::I64, 64);
        let exponent = b.ins().isub(width, leading);
        let one = b.ins().iconst(types::I64, 1);
        let capacity = b.ins().ishl(one, exponent);
        let mut reserved = self.allocate(b, capacity, element, false, decline)?;
        packed::store(b, reserved[0], element, values)?;
        reserved[1] = one;
        reserved[4] = one;
        b.ins().jump(
            done,
            &reserved.into_iter().map(Into::into).collect::<Vec<_>>(),
        );
        b.switch_to_block(decline);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        let next = self.append_growing(b, view, values, element, length, error, checked)?;
        b.ins().jump(done, &next.into_iter().map(Into::into).collect::<Vec<_>>());
        b.switch_to_block(done);
        Ok(b.block_params(done).to_vec())
    }

    fn append_growing(
        &self,
        b: &mut FunctionBuilder<'_>,
        view: &[Value],
        values: &[Value],
        element: &Type,
        length: Value,
        error: Block,
        checked: Option<CheckedAppend<'_>>,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let grow = b.ins().icmp(IntCC::UnsignedGreaterThan, length, view[2]);
        let yes = b.create_block();
        let done = b.create_block();
        b.append_block_param(done, types::I64);
        b.ins().brif(grow, yes, &[], done, &[view[2].into()]);
        b.switch_to_block(yes);
        let twice = checked_add(b, view[2], view[2], error);
        let four = b.ins().iconst(types::I64, 4);
        let capacity = b.ins().umax(twice, four);
        b.ins().jump(done, &[capacity.into()]);
        b.switch_to_block(done);
        let capacity = b.block_params(done)[0];
        self.append_at_capacity(b, view, values, element, true, length, capacity, error, checked)
    }
    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        source_schema: &mech_core::SchemaBody,
        consume: bool,
        retire_before_change: &[usize],
        site: usize,
        private: Option<&super::private_chains::Admitted<'_>>,
        bounded: Option<&super::checked_entry::provenance::LoopSites>,
        production: bool,
        operation: P,
        operands: &[V],
        output: V,
        checked_spans: &mut Vec<super::checked_entry::production_spans::SpanAnchor>,
        checked_reads: &mut Vec<ReadAnchor>,
        checked_stores: &mut Vec<ScalarStores<[Value; 4]>>,
        checked_writables: &mut Vec<WritableSpan<[Value; 7]>>,
        allocation_counts: &mut Vec<(Inst, Value)>,
        retirement_source: Option<(u32, Option<u32>)>,
        retirements: &mut Vec<super::checked_entry::production_retirement::Retirement<Value>>,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ty = layout.ty(output.get());
        let element = ty.element()?;
        let width = element.packed_bytes.unwrap();
        let base = layout.slot(output.get());
        let one = b.ins().iconst(types::I64, 1);
        let zero = b.ins().iconst(types::I64, 0);
        let expected = match operation {
            P::SequenceClear | P::MatrixConversion => 1,
            P::MatrixHorizontal(count @ 1..) => count,
            P::SequenceWithCapacity | P::SequenceReserve | P::SequenceAppend => 2,
            P::SequenceAppendLeBytes | P::MatrixIndexedReplace => 3,
            P::SequenceAppendSublist | P::MatrixCellReplace => 4,
            _ => return Err(backend("compact unresolved concrete array operation")),
        };
        if operands.len() != expected {
            return Err(backend("compact concrete array source arity mismatch"));
        }
        if operation == P::SequenceWithCapacity {
            unsigned(element)?;
            same_elements(element, layout.ty(operands[0].get()))?;
            let capacity = words.read(b, layout.slot(operands[1].get()));
            let mark = bounded.and_then(|proof| proof.allocation(site));
            let (out, call) = self.allocate_marked(b, capacity, element, element.packed_align, false, error, mark)?;
            if mark.is_some() {
                allocation_counts.push((call, capacity));
            }
            write(words, b, base, &out);
            return Ok(());
        }
        if operation == P::MatrixHorizontal(1) {
            same_elements(element, layout.ty(operands[0].get()))?;
            let values = read(words, b, layout, operands[0]);
            let mut out = self.allocate(b, one, element, false, error)?;
            packed::store(b, out[0], element, &values)?;
            out[1] = one;
            out[4] = one;
            write(words, b, base, &out);
            return Ok(());
        }
        // Pack each element of a flat row literal directly into its result.
        if matches!(operation, P::MatrixHorizontal(_))
            && operands
                .iter()
                .all(|value| layout.ty(value.get()).as_ref() == element.as_ref())
        {
            if expected
                .checked_mul(width)
                .is_none_or(|bytes| bytes > i64::MAX as usize)
            {
                return Err(backend("compact row literal exceeds addressable storage"));
            }
            let count = b.ins().iconst(types::I64, expected as i64);
            let mut out = self.allocate(b, count, element, false, error)?;
            for (ordinal, &value) in operands.iter().enumerate() {
                let address = b.ins().iadd_imm(out[0], (ordinal * width) as i64);
                let values = read(words, b, layout, value);
                packed::store(b, address, element, &values)?;
            }
            out[1] = count;
            out[4] = count;
            write(words, b, base, &out);
            return Ok(());
        }
        let source = operands[0];
        same_elements(element, layout.ty(source.get()).element()?)?;
        let view = read(words, b, layout, source);
        let out = match operation {
            P::SequenceClear => {
                unsigned(element)?;
                row(b, &view, error);
                let mut out = view;
                out[1] = zero;
                out[3] = one;
                out[4] = zero;
                out
            }
            P::MatrixConversion => {
                row(b, &view, error);
                view
            }
            P::SequenceReserve => {
                // The enclosing certified mutation tags writable copies with the old prefix extent.
                // Capacity changes here; initialized length is carried through both successors.
                unsigned(element)?;
                row(b, &view, error);
                let additional = words.read(b, layout.slot(operands[1].get()));
                let (sum, overflow) = b.ins().uadd_overflow(view[1], additional);
                let max = b.ins().iconst(types::I64, -1);
                let minimum = b.ins().select(overflow, max, sum);
                let need = b.ins().icmp(IntCC::UnsignedGreaterThan, minimum, view[2]);
                let grow = b.create_block();
                let done = b.create_block();
                for _ in 0..6 {
                    b.append_block_param(done, types::I64);
                }
                b.ins().brif(
                    need,
                    grow,
                    &[],
                    done,
                    &view.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                b.switch_to_block(grow);
                let out = self.writable_recorded(b, &view, consume, minimum, element, error,
                    bounded.and_then(|proof| proof.direct_writable(site)), checked_writables)?;
                b.ins().jump(
                    done,
                    &out.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                b.switch_to_block(done);
                b.block_params(done).to_vec()
            }
            P::SequenceAppend => {
                unsigned(element)?;
                row(b, &view, error);
                same_elements(element, layout.ty(operands[1].get()))?;
                let values = read(words, b, layout, operands[1]);
                let checked = if bounded.is_some_and(|proof| proof.scalar_append(site)) {
                    Some(CheckedAppend {
                        site: bounded.and_then(|proof| proof.direct_writable(site))
                            .ok_or_else(|| backend("certified scalar append lacks its copy bound"))?,
                        stores: checked_stores,
                        writables: checked_writables,
                    })
                } else {
                    None
                };
                self.append_values(b, &view, &values, element, consume, error, checked)?
            }
            P::MatrixIndexedReplace | P::MatrixCellReplace => {
                same_elements(element, layout.ty(operands[1].get()))?;
                if !integer_element(element)
                    && !matches!(
                        element.kind,
                        LayoutKind::Scalar {
                            bytes: 8,
                            float: true,
                            ..
                        }
                    )
                {
                    return Err(backend(
                        "compact indexed equality requires exact scalar words",
                    ));
                }
                let selector = words.read(b, layout.slot(operands[2].get()));
                let guard_block = b.current_block().expect("indexed replacement bounds");
                let index = selector;
                let physical = if operation == P::MatrixCellReplace {
                    let column = words.read(b, layout.slot(operands[3].get()));
                    cell_ordinal(b, index, column, view[3], view[4], view[1], error)
                } else {
                    let index = b.ins().iadd_imm(index, -1);
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, index, view[1]);
                    guard(b, valid, error, BOUNDS);
                    super::super::codegen::numeric_words::linear_ordinal(
                        b,
                        index,
                        view[3],
                        view[4],
                        source_schema,
                    )
                };
                let bytes = b.ins().imul_imm(physical, width as i64);
                let address = b.ins().iadd(view[0], bytes);
                let values = read(words, b, layout, operands[1]);
                let proof = bounded.and_then(|proof| proof.replacement(site));
                if private.is_some_and(|proof| proof.permits(site, source, output)) {
                    // The enclosing interval has already selected its current
                    // sole-owner guard. Exact element, original bounds and
                    // current-schema translation above are unchanged. No
                    // capacity or identity changes, aliases, or prechange
                    // retirement may occur inside this capability's interval.
                    let first = b.func.dfg.num_insts();
                    packed::store(b, address, element, &values)?;
                    if let Some(proof) = proof {
                        let end = b.func.dfg.num_insts();
                        let finish = b.current_block().expect("private indexed replacement finish");
                        checked_stores.push(ScalarStores::capture_replacement(
                            b.func, proof.site, [view[0], bytes, values[0], one], first..end, finish, proof.width, true,
                        )?);
                    }
                    write(words, b, base, &view);
                    return Ok(());
                }
                let old = packed::load(b, address, element)?;
                if let Some(source) = proof {
                    checked_reads.push(ReadAnchor::record(
                        b, source, None, guard_block, &old, width,
                        ReadOperands {
                            data: view[0], selector, length: view[1], rows: view[3],
                            columns: view[4], physical,
                        },
                    )?);
                }
                let mut same = b.ins().iconst(types::I8, 1);
                for (&a, &z) in old.iter().zip(&values) {
                    let equal = b.ins().icmp(IntCC::Equal, a, z);
                    same = b.ins().band(same, equal);
                }
                let change = b.create_block();
                let done = b.create_block();
                for _ in 0..6 {
                    b.append_block_param(done, types::I64);
                }
                b.ins().brif(
                    same,
                    done,
                    &view.iter().copied().map(Into::into).collect::<Vec<_>>(),
                    change,
                    &[],
                );
                b.switch_to_block(change);
                // Bounds, original value loads and unchanged-result selection
                // precede any retirement. No source data is modified here.
                for &slot in retire_before_change {
                    let owner = words.read(b, slot);
                    if let Some(observer) = self.retirement_observer {
                        let selected = b.ins().icmp_imm(IntCC::NotEqual, owner, 0);
                        let selected = b.ins().uextend(types::I64, selected);
                        let site = b.ins().iconst(types::I64, (site as u64 | (1 << 60)) as i64);
                        b.ins().call(observer, &[self.heap, site, selected]);
                    }
                    self.retire_checked(b, words, &[slot], error, retirement_source, retirements)?;
                }
                let indexed = self
                    .indexed_stores
                    .as_ref()
                    .filter(|_| consume)
                    .and_then(|stores| stores.store(element, bytes, &values, done));
                let inline = self.inline_f64_writable.as_ref().and_then(|(import, sites)| {
                    (indexed.is_none() && sites.get(site) == Some(&true)).then_some(*import)
                });
                let out = if let Some(proof) = proof.filter(|_| indexed.is_none()) {
                    self.writable_recorded(b, &view, consume, view[2], element, error,
                        Some(proof.site), checked_writables)?
                } else {
                    self.writable_backing(b, &view, consume, view[2], element, error, indexed, inline, None)?.0
                };
                // A shared fallback stores after acquiring its backing and
                // jumps to the original result. Only the inline reuse reaches
                // this store when the fallback has been shared.
                let address = b.ins().iadd(out[0], bytes);
                let first = b.func.dfg.num_insts();
                packed::store(b, address, element, &values)?;
                if let Some(proof) = proof.filter(|_| indexed.is_none()) {
                    let end = b.func.dfg.num_insts();
                    let finish = b.current_block().expect("indexed replacement finish");
                    checked_stores.push(ScalarStores::capture_replacement(
                        b.func, proof.site, [out[0], bytes, values[0], one], first..end, finish, proof.width, false,
                    )?);
                }
                b.ins().jump(
                    done,
                    &out.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                b.switch_to_block(done);
                b.block_params(done).to_vec()
            }
            P::SequenceAppendLeBytes => {
                if width != 1 {
                    return Err(backend("compact little-endian append requires U8 elements"));
                }
                unsigned(element)?;
                row(b, &view, error);
                let value = words.read(b, layout.slot(operands[1].get()));
                let count = words.read(b, layout.slot(operands[2].get()));
                let valid = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, count, 8);
                let guard_block = b.current_block().expect("scalar append count guard");
                guard(b, valid, error, INVALID);
                let count_guard = b.func.layout.last_inst(guard_block).expect("checked scalar count branch");
                let length = checked_add(b, view[1], count, error);
                let capacity = self.grown_capacity(b, view[2], length, width, error);
                let mut out = self.writable_recorded(b, &view, consume, capacity, element, error,
                    bounded.and_then(|proof| proof.direct_writable(site)), checked_writables)?;
                let first = b.func.dfg.num_insts();
                let begin = b.current_block().expect("scalar append start block");
                if let Some(packing) = self.pack_le_stores {
                    let address = b.ins().iadd(out[0], view[1]);
                    super::le_scalar_stores::store(b, address, value, count, packing);
                } else {
                    for i in 0..8 {
                        let selected = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, count, i);
                        let put = b.create_block();
                        let next = b.create_block();
                        b.ins().brif(selected, put, &[], next, &[]);
                        b.switch_to_block(put);
                        let value = b.ins().ushr_imm(value, i * 8);
                        let value = b.ins().ireduce(types::I8, value);
                        let at = b.ins().iadd_imm(view[1], i);
                        let address = b.ins().iadd(out[0], at);
                        b.ins().store(MemFlags::new(), value, address, 0);
                        b.ins().jump(next, &[]);
                        b.switch_to_block(next);
                    }
                }
                if bounded.is_some_and(|proof| proof.scalar_append(site)) {
                    let end = b.func.dfg.num_insts();
                    let finish = b.current_block().expect("scalar append finish block");
                    checked_stores.push(ScalarStores::capture(
                        b.func, site as u32, [out[0], view[1], value, count], first..end, finish, Some((begin, count_guard)),
                    )?);
                }
                out[1] = length;
                out[3] = one;
                out[4] = length;
                out
            }
            P::SequenceAppendSublist | P::MatrixHorizontal(2) => {
                let other = read(words, b, layout, operands[1]);
                same_elements(element, layout.ty(operands[1].get()).element()?)?;
                row(b, &view, error);
                row(b, &other, error);
                let (start, count, span) = if operation == P::SequenceAppendSublist {
                    unsigned(element)?;
                    let begin = words.read(b, layout.slot(operands[2].get()));
                    let start = b.ins().umin(begin, other[1]);
                    let remaining = b.ins().isub(other[1], start);
                    let request = words.read(b, layout.slot(operands[3].get()));
                    let count = b.ins().umin(request, remaining);
                    (start, count, Some((begin, request)))
                } else {
                    (zero, other[1], None)
                };
                let length = checked_add(b, view[1], count, error);
                let mut writable = None;
                let mut out = if operation == P::MatrixHorizontal(2) {
                    if production {
                        b.set_srcloc(ProductionRole::Acquire.location(0));
                    }
                    let mut out = self.allocate(b, length, element, false, error)?;
                    let bytes = b.ins().imul_imm(view[1], width as i64);
                    let copy = self.copy(b, out[0], view[0], bytes);
                    if production {
                        b.func.set_srcloc(copy, ProductionRole::Copy.location(0));
                        b.set_srcloc(Default::default());
                    }
                    out[1] = view[1];
                    out
                } else {
                    let capacity = self.grown_capacity(b, view[2], length, width, error);
                    let mark = if bounded.is_some_and(|proof| proof.is_production() && proof.span(site).is_some()) {
                        let site = u32::try_from(site).map_err(|_| backend("production copy source exceeds checked range"))?;
                        Some(super::checked_entry::production_marks::span_writable(site)
                            .ok_or_else(|| backend("production writable span has no source identity"))?)
                    } else {
                        None
                    };
                    let (out, call, uniqueness) = self.writable_backing(b, &view, consume, capacity, element, error, None, None, mark)?;
                    if let Some(marker) = mark {
                        let row: [Value; 6] = view.as_slice().try_into()
                            .map_err(|_| backend("production writable span requires a row view"))?;
                        writable = Some((marker, call, row, capacity, uniqueness));
                    }
                    out
                };
                let at = b.ins().imul_imm(view[1], width as i64);
                let dest = b.ins().iadd(out[0], at);
                let at = b.ins().imul_imm(start, width as i64);
                let source = b.ins().iadd(other[0], at);
                let bytes = b.ins().imul_imm(count, width as i64);
                let copy = self.copy(b, dest, source, bytes);
                if production {
                    b.func.set_srcloc(copy, ProductionRole::Copy.location(1));
                } else if let Some(location) = bounded.and_then(|proof| proof.span(site)) {
                    b.func.set_srcloc(copy, location);
                    if let Some((begin, request)) = span
                        && let Some((marker, call, row, capacity, uniqueness)) = writable
                    {
                        checked_spans.push(super::checked_entry::production_spans::SpanAnchor::capture(
                            location, copy, width, [out[0], view[1], other[0], other[1], begin, request],
                        )?.with_writable(marker, call, row, capacity, consume, element.packed_align, uniqueness)?);
                    }
                }
                out[1] = length;
                out[3] = one;
                out[4] = length;
                out
            }
            _ => {
                return Err(backend(
                    "compact concrete operation was not exhaustively lowered",
                ));
            }
        };
        write(words, b, base, &out);
        let _ = offset(base)?;
        Ok(())
    }
}

/// A positive, fully overwritten result of a shape-proved borrowed product.
pub(super) fn allocate_exact_borrowed_product_output<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    heap: Value,
    count: Value,
    rows: Value,
    columns: Value,
    error: Block,
) -> Result<[Value; 6], NativeCompileError> {
    let alloc = declare_import(
        module,
        "mech_compact_allocate_exact_borrowed_product_output",
        2,
        2,
    )?;
    let alloc = module.declare_func_in_func(alloc, b.func);
    let call = b.ins().call(alloc, &[heap, count]);
    let (data, owner) = backing_result(b, call, error);
    Ok([data, count, count, rows, columns, owner])
}

/// Reserve an owned F64 bank after checking it against the input spans.
pub(super) fn allocate_checked_f64_output<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    symbol: &str,
    heap: Value,
    count: Value,
    rows: Value,
    columns: Value,
    input_layout: [Value; 2],
    error: Block,
) -> Result<[Value; 6], NativeCompileError> {
    let alloc = declare_import(module, symbol, 4, 2)?;
    let alloc = module.declare_func_in_func(alloc, b.func);
    let call = b
        .ins()
        .call(alloc, &[heap, count, input_layout[0], input_layout[1]]);
    let (data, owner) = backing_result(b, call, error);
    Ok([data, count, count, rows, columns, owner])
}

fn mark_value(b: &mut FunctionBuilder<'_>, value: Value, location: cranelift_codegen::ir::SourceLoc) {
    let ValueDef::Result(inst, _) = b.func.dfg.value_def(value) else {
        unreachable!("compact memory result definition")
    };
    b.func.set_srcloc(inst, location);
}
