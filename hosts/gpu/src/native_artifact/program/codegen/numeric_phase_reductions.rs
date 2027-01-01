//! Compose the maintained checked scalar map emitter inside one phase loan.
//! Only a fixed stack frame is local; all pointers belong to admitted phase
//! roots. Failure discards the fold and resumes before the original range.
pub(in crate::native_artifact::program) use super::numeric_map_dots::cells::SelectedRow;
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::prepare::{
    numeric_maps::Matrix as SourceMatrix,
    numeric_phase::{Fold, post_write::PostWrite},
    readonly_numeric::{Array, ArrayStorage, Proof},
};
use crate::native_artifact::program::runtime::{
    NativeNumericMapFrame as Frame, NativeNumericMapMatrixView as Matrix,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind, Value, condcodes::IntCC,
    types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    mem::{offset_of, size_of},
};

// Compiler-local inventory for the two mutually exclusive source epochs. Each
// entry belongs to this function and its exact source action and region. It
// never contains a runtime address; each use emits its own stack_addr.
#[derive(Default)]
pub(super) struct SlotInventory {
    slots: RefCell<BTreeMap<(usize, usize, usize, u8), (u32, u8, StackSlot)>>,
}
pub(super) struct SourceSlots<'a> {
    inventory: &'a SlotInventory,
    site: usize,
    candidate: bool,
    occurrences: RefCell<BTreeMap<usize, usize>>,
}
impl SlotInventory {
    pub(super) fn source(&self, site: usize, candidate: bool) -> SourceSlots<'_> {
        SourceSlots {
            inventory: self,
            site,
            candidate,
            occurrences: RefCell::new(BTreeMap::new()),
        }
    }
    // Mirror the generic emitter's exact nested source traversal. Direct-cell
    // lowering returns before that traversal and does not use output scratch.
    pub(super) fn preflight(
        &self,
        site: usize,
        region: &crate::native_artifact::program::prepare::numeric_maps::Region,
        direct: bool,
        scratch: Option<u32>,
    ) -> bool {
        fn frames(
            slots: &BTreeMap<(usize, usize, usize, u8), (u32, u8, StackSlot)>,
            site: usize,
            region: &crate::native_artifact::program::prepare::numeric_maps::Region,
            direct: bool,
            occurrences: &mut BTreeMap<usize, usize>,
        ) -> bool {
            let identity = region as *const _ as usize;
            let occurrence = occurrences.entry(identity).or_default();
            let key = (site, identity, *occurrence, 0);
            *occurrence += 1;
            if !slots
                .get(&key)
                .is_some_and(|&(size, align, _)| size == size_of::<Frame>() as u32 && align == 3)
            {
                return false;
            }
            direct
                || region.body.iter().all(|site_at| {
                    region
                        .nested
                        .iter()
                        .find(|child| child.source.entry == *site_at)
                        .is_none_or(|child| {
                            frames(slots, site, &child.source.region, false, occurrences)
                        })
                })
        }
        if direct && scratch.is_some() {
            return false;
        }
        let slots = self.slots.borrow();
        frames(&slots, site, region, direct, &mut BTreeMap::new())
            && scratch.is_none_or(|bytes| {
                slots
                    .get(&(site, 0, 0, 1))
                    .is_some_and(|&(size, align, _)| size == bytes && align == 3)
            })
    }
}
impl SourceSlots<'_> {
    fn slot(
        &self,
        b: &mut FunctionBuilder<'_>,
        identity: usize,
        occurrence: usize,
        role: u8,
        size: u32,
    ) -> Result<Value, NativeCompileError> {
        let key = (self.site, identity, occurrence, role);
        let slot = if self.candidate {
            let slots = self.inventory.slots.borrow();
            let &(actual, align, slot) = slots
                .get(&key)
                .ok_or_else(|| backend("transaction slot escaped preflight"))?;
            if actual != size || align != 3 {
                return Err(backend("transaction slot geometry changed after preflight"));
            }
            slot
        } else {
            let mut slots = self.inventory.slots.borrow_mut();
            if slots.contains_key(&key) {
                return Err(backend("duplicate source stack slot"));
            }
            let slot =
                b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, size, 3));
            slots.insert(key, (size, 3, slot));
            slot
        };
        Ok(b.ins().stack_addr(types::I64, slot, 0))
    }
    fn frame(
        &self,
        b: &mut FunctionBuilder<'_>,
        region: &crate::native_artifact::program::prepare::numeric_maps::Region,
    ) -> Result<Value, NativeCompileError> {
        let identity = region as *const _ as usize;
        let occurrence = {
            let mut occurrences = self.occurrences.borrow_mut();
            let occurrence = occurrences.entry(identity).or_default();
            let result = *occurrence;
            *occurrence += 1;
            result
        };
        self.slot(b, identity, occurrence, 0, size_of::<Frame>() as u32)
    }
    pub(super) fn scratch(
        &self,
        b: &mut FunctionBuilder<'_>,
        bytes: u32,
    ) -> Result<Value, NativeCompileError> {
        self.slot(b, 0, 0, 1, bytes)
    }
}

/// Current descriptor of a matrix owned throughout the inlined source region.
/// This grants no permission to move, hoist, or treat payload loads as readonly.
#[derive(Clone, Copy)]
pub(super) struct AdmittedView {
    pub(super) index: usize,
    lanes: [Value; 4],
    pub(super) geometry: [u64; 3],
}

impl AdmittedView {
    #[cfg(test)]
    fn geometry(
        plan: &Plan,
        proof: &Proof,
        fold: &Fold,
        stable: &std::collections::BTreeSet<usize>,
        index: usize,
    ) -> Option<[u64; 3]> {
        let root = *fold.arrays.get(index)?;
        let array = proof.arrays.get(root)?;
        let child = fold.source.region.matrices.get(index)?;
        Self::capture_geometry(plan, array, child, stable.contains(&root))
    }

    pub(super) fn capture_geometry(
        plan: &Plan,
        array: &Array,
        child: &SourceMatrix,
        stable: bool,
    ) -> Option<[u64; 3]> {
        let ArrayStorage::Capture { value } = array.storage else {
            return None;
        };
        if !stable || !array.immutable_capture() || child.value != value || child.width != 8 {
            return None;
        }
        let mech_core::SchemaBody::Matrix { element, .. } =
            plan.values().get(value as usize)?.definition().body()
        else {
            return None;
        };
        if element.as_ref() != &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W64) {
            return None;
        }
        source_geometry(plan, array, child)
    }

    pub(super) fn for_nested(
        self,
        parent: &SourceMatrix,
        child: &SourceMatrix,
        index: usize,
    ) -> Option<Self> {
        (parent.value == child.value && parent.width == child.width)
            .then_some(Self { index, ..self })
    }

    pub(super) fn use_pointer(&mut self, pointer: Value) {
        self.lanes[0] = pointer;
    }

    pub(super) fn words(self) -> (Value, Value, Value, Value) {
        let [pointer, cells, rows, columns] = self.lanes;
        (pointer, cells, rows, columns)
    }
}

pub(super) fn source_geometry(
    plan: &Plan,
    array: &Array,
    child: &SourceMatrix,
) -> Option<[u64; 3]> {
    use mech_engine::native_artifact::NativeIterationAction;

    if array.width != child.width || !matches!(child.width, 1 | 2 | 4 | 8) {
        return None;
    }
    let ty = plan.values().get(child.value as usize)?;
    if array.schema != ty.schema() {
        return None;
    }
    let definition = ty.definition();
    for site in [array.witness, child.witness as usize] {
        let NativeIterationAction::LibraryCall { template, .. } = plan.blocks().get(site)?.action()
        else {
            return None;
        };
        if template.inputs().first()? != definition {
            return None;
        }
    }
    let geometry = super::numeric_map::fixed_geometry(definition.body())?;
    (geometry[0] <= isize::MAX as u64 / u64::from(child.width)).then_some(geometry)
}

/// Bank geometry certified by the enclosing transaction. Complete map
/// publications can change an entry pointer to its own allocated bank, so
/// consumers must bind the current SSA pointer rather than capture an address
/// at transaction entry. A cold continuation or rollback has no such proof.
pub(super) struct BankViews {
    private: BTreeMap<usize, [u64; 3]>,
    used: RefCell<BTreeSet<(u32, usize, [u64; 3])>>,
}

impl BankViews {
    pub(super) fn derive(proof: &Proof, post_write: Option<&PostWrite>) -> Self {
        let mut private = BTreeMap::new();
        for bank in &proof.map_banks {
            let [rows, columns] = bank.extents;
            if rows.checked_mul(columns) == Some(bank.elements) && bank.elements != 0 {
                private.insert(bank.array, [bank.elements, rows, columns]);
            }
        }
        if let Some(post_write) = post_write {
            let [rows, columns] = post_write.extents;
            private.insert(post_write.array, [post_write.elements, rows, columns]);
        }
        Self {
            private,
            used: RefCell::default(),
        }
    }

    pub(super) fn selected(&self) -> Vec<(u32, usize, [u64; 3])> {
        self.used.borrow().iter().copied().collect()
    }

    fn geometry(
        &self,
        plan: &Plan,
        proof: &Proof,
        root: usize,
        child: &SourceMatrix,
    ) -> Option<[u64; 3]> {
        let geometry = self.proved_geometry(plan, proof, root, child)?;
        self.used
            .borrow_mut()
            .insert((child.witness, root, geometry));
        Some(geometry)
    }

    pub(super) fn proved_geometry(
        &self,
        plan: &Plan,
        proof: &Proof,
        root: usize,
        child: &SourceMatrix,
    ) -> Option<[u64; 3]> {
        let geometry = *self.private.get(&root)?;
        let array = proof.arrays.get(root)?;
        if array.appends || !array.writable {
            return None;
        }
        match array.storage {
            ArrayStorage::Carrier { .. } | ArrayStorage::TaggedCarrier { .. } => {}
            ArrayStorage::PhaseLocal { extents, .. } if geometry[1..] == extents => {}
            _ => return None,
        }
        // Exact selected schemas cover the original owner as well as the new
        // bank. The checked phase versions prove the same current root and, for
        // a local, a completed producer before its first possible use.
        (source_geometry(plan, array, child)? == geometry).then_some(geometry)
    }
}

pub(super) fn child_views(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    plan: &Plan,
    proof: &Proof,
    roots: &[usize],
    children: &[SourceMatrix],
    stable: Option<&BTreeSet<usize>>,
    banks: Option<&BankViews>,
) -> Result<(Vec<[Value; 4]>, Vec<AdmittedView>), NativeCompileError> {
    if roots.len() != children.len() {
        return Err(backend("phase child lost its exact matrix inventory"));
    }
    let mut admitted = Vec::new();
    let values = roots
        .iter()
        .zip(children)
        .enumerate()
        .map(|(index, (&root, child))| {
            let home = shadow + proof.view(root);
            let geometry = stable
                .and_then(|stable| {
                    AdmittedView::capture_geometry(
                        plan,
                        &proof.arrays[root],
                        child,
                        stable.contains(&root),
                    )
                })
                .or_else(|| banks.and_then(|banks| banks.geometry(plan, proof, root, child)));
            if let Some(geometry) = geometry {
                let pointer = words.read(b, home);
                let [cells, rows, columns] = geometry.map(|n| b.ins().iconst(types::I64, n as i64));
                let lanes = [pointer, cells, rows, columns];
                admitted.push(AdmittedView {
                    index,
                    lanes,
                    geometry,
                });
                lanes
            } else {
                std::array::from_fn(|lane| words.read(b, home + lane))
            }
        })
        .collect();
    Ok((values, admitted))
}

#[derive(Clone, Copy)]
pub(super) struct FoldViews<'a> {
    pub words: &'a [[Value; 4]],
    pub admitted: &'a [AdmittedView],
}

#[cfg(test)]
#[test]
fn immutable_reduction_view_requires_a_stable_binding_and_both_source_schemas() {
    use crate::native_artifact::codegen::control::plan::CodePlan;
    use crate::native_artifact::program::prepare::{
        PreparedNativeProgram, readonly_numeric::Operation,
    };
    use mech_engine::{CanonicalSourceFrontend, native_artifact::lower_native_program_artifact};
    use mech_syntax::document::{
        AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
        parse_canonical_document,
    };

    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/polybench/durbin.mec"
    ));
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(1), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean());
    let catalog = mech_stdlib::source_catalog();
    let artifact = CanonicalSourceFrontend
        .compile_document_with_catalog(
            &DocumentSyntax::cast(parsed.syntax()).unwrap(),
            catalog.clone(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(
        &mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
    )
    .unwrap();
    for artifact in [artifact, decoded] {
        let plan = lower_native_program_artifact(&artifact, &catalog).unwrap();
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut captured = 0;
        let mut carried = 0;
        for region in &prepared.metadata().closed_tails.regions {
            let Some(proof) = &region.numeric else {
                continue;
            };
            let stable = super::numeric_captured_reads::stable_arrays(
                CodePlan::Program(&prepared),
                region,
                proof,
            );
            for (_, operation) in &proof.actions {
                let Operation::Reduce { fold } = operation else {
                    continue;
                };
                for (i, &root) in fold.arrays.iter().enumerate() {
                    let axes = |proof: &Proof, fold: &Fold| {
                        AdmittedView::geometry(prepared.plan(), proof, fold, &stable, i)
                    };
                    if proof.arrays[root].immutable_capture() {
                        assert_eq!(axes(proof, fold), Some([40, 40, 1]));
                        assert_eq!(
                            AdmittedView::geometry(
                                prepared.plan(),
                                proof,
                                fold,
                                &Default::default(),
                                i
                            ),
                            None
                        );
                        let mut changed = proof.clone();
                        changed.arrays[root].writable = true;
                        assert_eq!(axes(&changed, fold), None);
                        let mut changed = fold.as_ref().clone();
                        changed.source.region.matrices[i].witness = u32::MAX;
                        assert_eq!(axes(proof, &changed), None);
                        changed = fold.as_ref().clone();
                        changed.source.region.matrices[i].value ^= 1;
                        assert_eq!(axes(proof, &changed), None);
                        changed = fold.as_ref().clone();
                        changed.source.region.matrices[i].width = 4;
                        assert_eq!(axes(proof, &changed), None);
                        captured += 1;
                    } else {
                        assert!(proof.arrays[root].writable);
                        assert_eq!(axes(proof, fold), None);
                        carried += 1;
                    }
                }
            }
        }
        assert_eq!((captured, carried), (1, 1));
    }
}

fn require(b: &mut FunctionBuilder<'_>, good: Value, miss: Block) {
    let next = b.create_block();
    b.ins().brif(good, next, &[], miss, &[]);
    b.switch_to_block(next);
}
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    fold: &Fold,
    plan: &Plan,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    stable: Option<&std::collections::BTreeSet<usize>>,
    miss: Block,
) -> Result<(), NativeCompileError> {
    emit_fold(
        b,
        words,
        shadow,
        proof,
        fold,
        plan,
        typed_folds,
        ordered_dots,
        affine_cells,
        miss,
        None,
        false,
        stable,
        None,
    )
    .map(|_| ())
}
pub(super) fn emit_recorded(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    fold: &Fold,
    plan: &Plan,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    miss: Block,
    slots: Option<&SourceSlots<'_>>,
    stable: Option<&BTreeSet<usize>>,
    banks: Option<&BankViews>,
) -> Result<Vec<super::numeric_transaction::LoopBound>, NativeCompileError> {
    emit_fold(
        b,
        words,
        shadow,
        proof,
        fold,
        plan,
        typed_folds,
        ordered_dots,
        affine_cells,
        miss,
        slots,
        true,
        stable,
        banks,
    )
}
fn emit_fold(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    fold: &Fold,
    plan: &Plan,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    miss: Block,
    slots: Option<&SourceSlots<'_>>,
    recorded: bool,
    stable: Option<&BTreeSet<usize>>,
    banks: Option<&BankViews>,
) -> Result<Vec<super::numeric_transaction::LoopBound>, NativeCompileError> {
    let source = &fold.source;
    let first = words.read(b, source.first as usize);
    let last = words.read(b, source.last as usize);
    let (matrices, admitted) = child_views(
        b,
        words,
        shadow,
        plan,
        proof,
        &fold.arrays,
        &source.region.matrices,
        stable,
        banks,
    )?;
    let captures = source
        .region
        .captures
        .iter()
        .map(|&v| (v, words.read(b, v as usize)))
        .collect::<BTreeMap<_, _>>();
    let (value, loops) = emit_from_views_inner(
        b,
        source,
        plan,
        first,
        last,
        FoldViews {
            words: &matrices,
            admitted: &admitted,
        },
        &captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        miss,
        slots,
        recorded,
    )?;
    words.write(
        b,
        source
            .region
            .reduction
            .as_ref()
            .ok_or_else(|| backend("phase fold lost extraction"))?
            .scalar as usize,
        value,
    );
    Ok(loops)
}
/// Shared by a numeric phase and an enclosing native scalar map. Current
/// admitted views and SSA captures are supplied by the exact parent loan.
/// This emits only the existing checked map DAG and ordered F64 fold.
pub(super) fn emit_from_views(
    b: &mut FunctionBuilder<'_>,
    source: &crate::native_artifact::program::prepare::numeric_phase::Reduction,
    plan: &Plan,
    first: Value,
    last: Value,
    matrices: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    miss: Block,
) -> Result<Value, NativeCompileError> {
    emit_from_views_inner(
        b,
        source,
        plan,
        first,
        last,
        matrices,
        captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        miss,
        None,
        false,
    )
    .map(|(value, _)| value)
}
pub(super) fn emit_from_views_recorded(
    b: &mut FunctionBuilder<'_>,
    source: &crate::native_artifact::program::prepare::numeric_phase::Reduction,
    plan: &Plan,
    first: Value,
    last: Value,
    matrices: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    miss: Block,
    slots: Option<&SourceSlots<'_>>,
) -> Result<(Value, Vec<super::numeric_transaction::LoopBound>), NativeCompileError> {
    emit_from_views_inner(
        b,
        source,
        plan,
        first,
        last,
        matrices,
        captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        miss,
        slots,
        true,
    )
}
#[path = "numeric_phase_column_fold.rs"]
pub(super) mod column_fold;
#[path = "numeric_phase_row_dots.rs"]
pub(super) mod row_dots;

pub(super) fn fold_count(
    b: &mut FunctionBuilder<'_>,
    source: &crate::native_artifact::program::prepare::numeric_phase::Reduction,
    first: Value,
    last: Value,
    miss: Block,
) -> Value {
    let (mut count, overflow) = b.ins().usub_overflow(last, first);
    let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    require(b, good, miss);
    if source.inclusive {
        let one = b.ins().iconst(types::I64, 1);
        let (next, overflow) = b.ins().uadd_overflow(count, one);
        count = next;
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, good, miss);
    }
    let good = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
    require(b, good, miss);
    // The maximum bounds an optimization attempt, never the source range.
    let good = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThanOrEqual, count, source.maximum as i64);
    require(b, good, miss);
    if source.constant_count {
        let good = b.ins().icmp_imm(IntCC::Equal, count, source.maximum as i64);
        require(b, good, miss);
    }
    if source.constant_count {
        // Retain the exact guarded source trip count as a native constant.
        b.ins().iconst(types::I64, source.maximum as i64)
    } else {
        count
    }
}

fn emit_from_views_inner(
    b: &mut FunctionBuilder<'_>,
    source: &crate::native_artifact::program::prepare::numeric_phase::Reduction,
    plan: &Plan,
    first: Value,
    last: Value,
    matrices: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    miss: Block,
    slots: Option<&SourceSlots<'_>>,
    recorded: bool,
) -> Result<(Value, Vec<super::numeric_transaction::LoopBound>), NativeCompileError> {
    let region = &source.region;
    let count = fold_count(b, source, first, last, miss);
    let (frame, loops) = emit_region_selected(
        b,
        region,
        plan,
        first,
        count,
        matrices,
        captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        None,
        None,
        None,
        None,
        recorded.then_some(source.maximum),
        None,
        None,
        miss,
        slots,
    )?;
    let value = b.ins().load(
        types::I64,
        MemFlags::new(),
        frame,
        offset_of!(Frame, fold) as i32,
    );
    Ok((value, loops))
}

pub(in crate::native_artifact) struct CompactMapOutput {
    pub data: Value,
    pub bytes: Value,
    /// When the old owner can be reused, the map wrote to separate scratch.
    /// Publish the selected cells into this old backing only after success.
    pub write_back: Option<(Value, Value)>,
    /// A larger transaction publishes selected cells only after all its maps succeed.
    pub deferred: bool,
    /// Checked start and row count for a source-proved invariant inner range.
    pub current_rectangle: Option<(Value, Value)>,
}

pub(in crate::native_artifact) enum CompactMapInput {
    Range { first: Value, count: Value },
    Values { data: Value, count: Value },
}

pub(in crate::native_artifact) struct CompactMapWork {
    pub fold: Option<Value>,
    pub selected: Option<Value>,
    pub copied_back: Option<Value>,
}

/// Emit a checked compact map or ordered scalar fold. The caller
/// retains the captured owners and handles release and replay. A masked result
/// uses either a complete private copy or scratch for selected write-back.
pub(in crate::native_artifact) fn emit_compact_map(
    b: &mut FunctionBuilder<'_>,
    region: &crate::native_artifact::program::prepare::numeric_maps::Region,
    plan: &Plan,
    input: CompactMapInput,
    matrices: &[[Value; 4]],
    captures: &BTreeMap<u32, Value>,
    output: Option<CompactMapOutput>,
    mask: Option<&crate::native_artifact::program::prepare::numeric_phase::masks::Mask>,
    miss: Block,
) -> Result<CompactMapWork, NativeCompileError> {
    let (first, count, source_words) = match input {
        CompactMapInput::Range { first, count } if region.range => (first, count, None),
        CompactMapInput::Values { data, count } if !region.range => {
            let first = b.ins().iconst(types::I64, 0);
            let bytes = b.ins().imul_imm(count, i64::from(region.input_width));
            (first, count, Some((data, bytes)))
        }
        _ => return Err(backend("compact map source differs from its closed region")),
    };
    let selection = mask
        .map(|mask| super::numeric_map::selection::Selection::new(b, mask, captures))
        .transpose()?;
    let whole_output_initialized = output.as_ref().and_then(|output| {
        if output.deferred {
            Some(b.ins().iconst(types::I8, 0))
        } else {
            output
                .write_back
                .map(|(reuse, _)| b.ins().icmp_imm(IntCC::Equal, reuse, 0))
        }
    });
    let computed = if let (Some(mask), Some(output)) = (mask, output.as_ref())
        && !output.deferred
        && output.current_rectangle.is_none()
        && let Some(row) = SelectedRow::derive(plan, region, mask)
    {
        let ordinary = b.create_block();
        let computed = b.create_block();
        b.set_cold_block(ordinary);
        let direct = output
            .write_back
            .filter(|_| row.replayable_in_place(mask.base()));
        let data = direct.map_or(output.data, |(reuse, original)| {
            b.ins().select(reuse, original, output.data)
        });
        let published = direct.map(|_| b.append_block_param(computed, types::I8));
        row.emit(
            b,
            plan,
            captures,
            matrices,
            [first, count],
            [data, output.bytes],
            direct.map(|(reuse, _)| (mask.base(), reuse)),
            None,
            ordinary,
        )?;
        if let Some((reuse, _)) = direct {
            b.ins().jump(computed, &[reuse.into()]);
        } else {
            b.ins().jump(computed, &[]);
        }
        b.switch_to_block(ordinary);
        Some((computed, published))
    } else {
        None
    };
    let (frame, _) = emit_region_selected(
        b,
        region,
        plan,
        first,
        count,
        FoldViews {
            words: matrices,
            admitted: &[],
        },
        captures,
        true,
        true,
        true,
        output.as_ref().map(|output| (output.data, output.bytes)),
        selection.as_ref(),
        whole_output_initialized,
        None,
        None,
        output.as_ref().and_then(|output| output.current_rectangle),
        source_words,
        miss,
        None,
    )?;
    let already_published = if let Some((computed, published)) = computed {
        if published.is_some() {
            let no = b.ins().iconst(types::I8, 0);
            b.ins().jump(computed, &[no.into()]);
        } else {
            b.ins().jump(computed, &[]);
        }
        b.switch_to_block(computed);
        published
    } else {
        None
    };
    let copied_back = if let Some((scratch, (reuse, base))) =
        output.and_then(|output| output.write_back.map(|route| (output.data, route)))
    {
        let selection = selection
            .as_ref()
            .ok_or_else(|| backend("compact map write-back lacks its selected domain"))?;
        let publish = b.create_block();
        let done = b.create_block();
        let copy = already_published.map_or(reuse, |published| {
            let unpublished = b.ins().icmp_imm(IntCC::Equal, published, 0);
            b.ins().band(reuse, unpublished)
        });
        b.ins().brif(copy, publish, &[], done, &[]);
        b.switch_to_block(publish);
        let mask = mask.expect("the write-back selection was built from the mask");
        if region.output_width != 8 {
            return Err(backend("compact selected publication requires F64 cells"));
        }
        super::numeric_phase_maps::publish_compact_selected_rows(
            b,
            selection,
            scratch,
            base,
            mask.columns(),
        );
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        Some(copy)
    } else {
        None
    };
    let fold = region.reduction.as_ref().map(|_| {
        b.ins().load(
            types::I64,
            MemFlags::new(),
            frame,
            offset_of!(Frame, fold) as i32,
        )
    });
    Ok(CompactMapWork {
        fold,
        selected: selection.as_ref().map(|selection| selection.count()),
        copied_back,
    })
}

/// Shared checked map DAG emission from current admitted views. The optional
/// destination is caller-owned scratch, never an additional mutable root loan.
pub(super) fn emit_region_with_selection(
    b: &mut FunctionBuilder<'_>,
    region: &crate::native_artifact::program::prepare::numeric_maps::Region,
    plan: &Plan,
    first: Value,
    count: Value,
    matrices: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    output: Option<(Value, Value)>,
    selection: Option<&super::numeric_map::selection::Selection>,
    whole_output_initialized: Option<Value>,
    miss: Block,
) -> Result<Value, NativeCompileError> {
    emit_region_selected(
        b,
        region,
        plan,
        first,
        count,
        matrices,
        captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        output,
        selection,
        whole_output_initialized,
        None,
        None,
        None,
        None,
        miss,
        None,
    )
    .map(|(frame, _)| frame)
}
pub(super) fn emit_region_recorded(
    b: &mut FunctionBuilder<'_>,
    region: &crate::native_artifact::program::prepare::numeric_maps::Region,
    plan: &Plan,
    first: Value,
    count: Value,
    matrices: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    output: Option<(Value, Value)>,
    selection: Option<&super::numeric_map::selection::Selection>,
    whole_output_initialized: Option<Value>,
    maximum: u64,
    miss: Block,
    slots: Option<&SourceSlots<'_>>,
) -> Result<(Value, Vec<super::numeric_transaction::LoopBound>), NativeCompileError> {
    emit_region_selected(
        b,
        region,
        plan,
        first,
        count,
        matrices,
        captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        output,
        selection,
        whole_output_initialized,
        None,
        Some(maximum),
        None,
        None,
        miss,
        slots,
    )
}
pub(super) fn emit_region_transactional(
    b: &mut FunctionBuilder<'_>,
    region: &crate::native_artifact::program::prepare::numeric_maps::Region,
    plan: &Plan,
    first: Value,
    count: Value,
    matrices: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    output: Option<(Value, Value)>,
    selection: Option<&super::numeric_map::selection::Selection>,
    whole_output_initialized: Option<Value>,
    same_cell: &super::numeric_map_dots::cells::SameCell<'_>,
    miss: Block,
    slots: Option<&SourceSlots<'_>>,
) -> Result<(Value, Vec<super::numeric_transaction::LoopBound>), NativeCompileError> {
    emit_region_selected(
        b,
        region,
        plan,
        first,
        count,
        matrices,
        captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        output,
        selection,
        whole_output_initialized,
        Some(same_cell),
        None,
        None,
        None,
        miss,
        slots,
    )
}
fn emit_region_selected(
    b: &mut FunctionBuilder<'_>,
    region: &crate::native_artifact::program::prepare::numeric_maps::Region,
    plan: &Plan,
    first: Value,
    count: Value,
    matrices: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    output: Option<(Value, Value)>,
    selection: Option<&super::numeric_map::selection::Selection>,
    whole_output_initialized: Option<Value>,
    transaction: Option<&super::numeric_map_dots::cells::SameCell<'_>>,
    recorded: Option<u64>,
    current_rectangle: Option<(Value, Value)>,
    source_words: Option<(Value, Value)>,
    miss: Block,
    slots: Option<&SourceSlots<'_>>,
) -> Result<(Value, Vec<super::numeric_transaction::LoopBound>), NativeCompileError> {
    let frame = if let Some(slots) = slots {
        slots.frame(b, region)?
    } else {
        let slot = b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            size_of::<Frame>() as u32,
            3,
        ));
        b.ins().stack_addr(types::I64, slot, 0)
    };
    let zero = b.ins().iconst(types::I64, 0);
    let one = b.ins().iconst(types::I64, 1);
    use crate::native_artifact::program::prepare::numeric_maps::RectangleBounds;
    let (rectangle_start, rectangle_rows) = match (
        region.rectangle.as_ref().map(|rectangle| &rectangle.bounds),
        current_rectangle,
    ) {
        (Some(RectangleBounds::Fixed { start, rows, .. }), None) => (
            b.ins().iconst(types::I64, *start as i64),
            b.ins().iconst(types::I64, *rows as i64),
        ),
        (Some(RectangleBounds::Current { .. }), Some(geometry)) => geometry,
        (None, None) => (zero, one),
        _ => {
            return Err(backend(
                "numeric rectangle lacks its source-proved geometry",
            ));
        }
    };
    for (at, word) in [
        (offset_of!(Frame, rectangle_start), rectangle_start),
        (offset_of!(Frame, rectangle_rows), rectangle_rows),
    ] {
        b.ins().store(MemFlags::new(), word, frame, at as i32);
    }
    let elements = if region.rectangle.is_some() {
        let rows = rectangle_rows;
        let (elements, overflow) = b.ins().umul_overflow(count, rows);
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, good, miss);
        elements
    } else {
        count
    };
    let (input, input_bytes) = source_words.unwrap_or((zero, zero));
    for (at, value) in [
        (offset_of!(Frame, input), input),
        (offset_of!(Frame, input_bytes), input_bytes),
        (offset_of!(Frame, output), zero),
        (offset_of!(Frame, capacity_bytes), zero),
        (offset_of!(Frame, output_count), zero),
        (offset_of!(Frame, fold), zero),
        (offset_of!(Frame, next), zero),
    ] {
        b.ins().store(MemFlags::new(), value, frame, at as i32);
    }
    if let Some((output, capacity)) = output {
        b.ins().store(
            MemFlags::new(),
            elements,
            frame,
            offset_of!(Frame, output_count) as i32,
        );
        b.ins().store(
            MemFlags::new(),
            output,
            frame,
            offset_of!(Frame, output) as i32,
        );
        b.ins().store(
            MemFlags::new(),
            capacity,
            frame,
            offset_of!(Frame, capacity_bytes) as i32,
        );
    }
    b.ins().store(
        MemFlags::new(),
        elements,
        frame,
        offset_of!(Frame, count) as i32,
    );
    b.ins().store(
        MemFlags::new(),
        count,
        frame,
        offset_of!(Frame, source_count) as i32,
    );
    for at in [offset_of!(Frame, epoch), offset_of!(Frame, issued)] {
        b.ins().store(MemFlags::new(), one, frame, at as i32);
    }
    b.ins().store(
        MemFlags::new(),
        first,
        frame,
        offset_of!(Frame, range_start) as i32,
    );
    for (at, width) in [
        (offset_of!(Frame, input_width), region.input_width),
        (offset_of!(Frame, output_width), region.output_width),
    ] {
        let value = b.ins().iconst(types::I64, i64::from(width));
        b.ins().store(MemFlags::new(), value, frame, at as i32);
    }
    if matrices.words.len() != region.matrices.len() {
        return Err(backend("fold lost its exact matrix inventory"));
    }
    for (index, view) in matrices.words.iter().enumerate() {
        if matrices.admitted.iter().any(|v| v.index == index) {
            continue;
        }
        for (lane, field) in [
            offset_of!(Matrix, input),
            offset_of!(Matrix, count),
            offset_of!(Matrix, rows),
            offset_of!(Matrix, columns),
        ]
        .into_iter()
        .enumerate()
        {
            let at = offset_of!(Frame, matrices) + index * size_of::<Matrix>() + field;
            b.ins().store(MemFlags::new(), view[lane], frame, at as i32);
        }
    }
    let complete = b.create_block();
    let arithmetic = b.create_block();
    b.append_block_param(arithmetic, types::I64);
    let loop_bounds = if let Some(same_cell) = transaction {
        super::numeric_map::emit_transactional(
            b,
            frame,
            region,
            plan,
            captures,
            typed_folds,
            ordered_dots,
            affine_cells,
            selection,
            whole_output_initialized,
            same_cell,
            slots,
            matrices.admitted,
            complete,
            arithmetic,
            miss,
        )?
    } else if let Some(maximum) = recorded {
        super::numeric_map::emit_recorded(
            b,
            frame,
            region,
            plan,
            captures,
            typed_folds,
            ordered_dots,
            affine_cells,
            selection,
            whole_output_initialized,
            maximum,
            slots,
            matrices.admitted,
            complete,
            arithmetic,
            miss,
        )?
    } else {
        super::numeric_map::emit_with_selection(
            b,
            frame,
            region,
            plan,
            captures,
            typed_folds,
            ordered_dots,
            affine_cells,
            selection,
            whole_output_initialized,
            matrices.admitted,
            complete,
            arithmetic,
            miss,
        )?;
        Vec::new()
    };
    b.switch_to_block(arithmetic);
    b.ins().jump(miss, &[]);
    b.switch_to_block(complete);
    Ok((frame, loop_bounds))
}
