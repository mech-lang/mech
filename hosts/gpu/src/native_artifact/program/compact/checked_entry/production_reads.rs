//! Bind a certified unsigned element read to its selected address and bound.

use super::{
    invalid, production_entry::RowVersion, production_operands::Operand, production_values::Words,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::common::unsigned_guard_facts::{GuardRanges, ReadExtent},
    program::{
        codegen::cfg_cleanup::{
            exact_integer, incoming_block_arguments, masked_integer_comparison, uniform_block_argument,
            unsigned_minimum, widened_integer_comparison,
        },
        compact::recipes::Recipe,
    },
};
use cranelift_codegen::{
    Context,
    dominator_tree::DominatorTree,
    flowgraph::ControlFlowGraph,
    ir::{self, InstructionData, Opcode, ValueDef, condcodes::IntCC, types},
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeMatchValue;
use std::collections::BTreeMap;

#[path = "production_packed_reads.rs"]
mod packed;
pub(in crate::native_artifact::program::compact) use packed::{
    MatrixAlternative, ObservedPackRead, PackAccess, PackElimination, PackOperands, PackReadAnchor, SourcePack,
};

#[path = "matrix_word_proof.rs"]
mod matrix_word;
pub(in crate::native_artifact::program::compact) use matrix_word::{
    MatrixWordWork, verify_matrix_word,
};

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) struct SourceRead {
    pub site: u32,
    pub scope: Option<u32>,
    pub(super) row: RowVersion,
    pub(super) selector: RowVersion,
    pub output: NativeMatchValue,
    pub width: u8,
    /// The source layout has a fixed unit dimension.
    pub linear: bool,
    /// Exact initialized length proved for all source alternatives of this
    /// same row. A storage or copy bound cannot be substituted here.
    pub(super) fixed_initialized: Option<u64>,
    pub(super) initialized_selector: Option<InitializedSelector>,
}

/// A positive one-based selector checked against the initialized lower bound
/// of the same source row. Reservation and upper bounds cannot make this.
#[derive(Clone, Copy, Debug)]
pub(super) struct InitializedSelector {
    maximum: u64,
    initialized: u64,
}

impl InitializedSelector {
    pub(super) fn prove(minimum: u64, maximum: u64, initialized: u64) -> Option<Self> {
        (minimum > 0 && minimum <= maximum && maximum <= initialized).then_some(Self { maximum, initialized })
    }
}

impl SourceRead {
    pub(in crate::native_artifact::program::compact) fn verify_recipe(
        self,
        actions: &[Recipe],
    ) -> Result<(), NativeCompileError> {
        if self.row.at != self.site
            || self.selector.at != self.site
            || !matches!(self.width, 1 | 2 | 4 | 8)
            || !matches!(actions.get(self.site as usize), Some(Recipe::Read { source, index, output, column: None })
                if (*source, *index, *output) == (self.row.value, self.selector.value, self.output))
        {
            return Err(invalid(
                "prepared read changed its certified row, selector, result or width",
            ));
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn verify_replacement(
        self, actions: &[Recipe], value: NativeMatchValue,
    ) -> Result<(), NativeCompileError> {
        use mech_engine::native_artifact::NativeCollectionPrimitive::MatrixIndexedReplace;
        if self.row.at != self.site || self.selector.at != self.site || !matches!(self.width, 1 | 2 | 4 | 8)
            || !matches!(actions.get(self.site as usize), Some(Recipe::Buffer { operation: MatrixIndexedReplace, operands, output })
                if operands.as_ref() == [self.row.value, value, self.selector.value] && *output == self.output)
        {
            return Err(invalid("prepared replacement changed its certified row, index, value or result"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) struct ReadOperands {
    pub data: ir::Value,
    pub selector: ir::Value,
    pub length: ir::Value,
    pub rows: ir::Value,
    pub columns: ir::Value,
    pub physical: ir::Value,
}

impl ReadOperands {
    fn words(self) -> [ir::Value; 6] {
        [
            self.data,
            self.selector,
            self.length,
            self.rows,
            self.columns,
            self.physical,
        ]
    }

    fn from_words([data, selector, length, rows, columns, physical]: [ir::Value; 6]) -> Self {
        Self {
            data,
            selector,
            length,
            rows,
            columns,
            physical,
        }
    }
}

#[derive(Clone, Copy)]
struct Access {
    source: SourceRead,
    marker: ir::SourceLoc,
    load: ir::Inst,
    guard: ir::Inst,
}

#[derive(Clone, Copy)]
struct Guard {
    inst: ir::Inst,
    condition: ir::Value,
}

pub(in crate::native_artifact::program::compact) struct ReadAnchor {
    access: Access,
    operands: ReadOperands,
}

impl ReadAnchor {
    pub fn record(
        b: &mut FunctionBuilder<'_>,
        source: SourceRead,
        private: Option<&super::super::private_chains::Admitted<'_>>,
        guard_block: ir::Block,
        values: &[ir::Value],
        stride: usize,
        operands: ReadOperands,
    ) -> Result<Self, NativeCompileError> {
        let bad = || invalid("indexed read lost its physical width, load or guard");
        let marker = match private {
            Some(proof) if proof.permits_read(source.site as usize) => {
                super::production_marks::private_read(source.site)
            }
            Some(_) => return Err(invalid("indexed read is outside its private interval")),
            None => super::production_marks::indexed_read(source.site),
        }.ok_or_else(bad)?;
        let [value] = values else { return Err(bad()) };
        let ValueDef::Result(load, 0) = b.func.dfg.value_def(*value) else {
            return Err(bad());
        };
        let guard = b.func.layout.last_inst(guard_block).ok_or_else(bad)?;
        if stride != usize::from(source.width) {
            return Err(bad());
        }
        b.func.set_srcloc(load, marker);
        Ok(Self::capture(source, marker, load, guard, operands))
    }

    pub fn capture(
        source: SourceRead,
        marker: ir::SourceLoc,
        load: ir::Inst,
        guard: ir::Inst,
        operands: ReadOperands,
    ) -> Self {
        Self {
            access: Access {
                source,
                marker,
                load,
                guard,
            },
            operands,
        }
    }

    pub fn inst(&self) -> ir::Inst {
        self.access.load
    }

    pub fn is_replaced_by(
        &self,
        f: &ir::Function,
        control: &ReadControl,
        replacement: SourceRead,
    ) -> bool {
        let source = self.access.source;
        source.site == replacement.site
            && source.scope == replacement.scope
            && source.row == replacement.row
            && source.selector == replacement.selector
            && source.output == replacement.output
            && source.width == replacement.width
            && f.layout.inst_block(self.access.load)
                .is_none_or(|block| !control.dom.is_reachable(block))
    }

    pub fn before_compaction(
        self,
        function: &ir::Function,
    ) -> Result<CompactedRead, NativeCompileError> {
        if function.layout.inst_block(self.access.load).is_none() {
            return Err(invalid("removed indexed read lacks a selected replacement witness"));
        }
        let operands = Words::before_compaction(function, self.operands.words())
            .ok_or_else(|| invalid("read has an unsupported current word definition"))?;
        Ok(CompactedRead {
            access: self.access,
            operands,
        })
    }
}

pub(in crate::native_artifact::program::compact) struct CompactedRead {
    access: Access,
    operands: Words<6>,
}

pub(in crate::native_artifact::program::compact) struct ReadControl {
    cfg: ControlFlowGraph,
    dom: DominatorTree,
    // All reads in a verification pass see the same immutable CFG.
    ranges: std::cell::OnceCell<GuardRanges>,
}

impl ReadControl {
    pub fn new(function: &ir::Function) -> Self {
        let cfg = ControlFlowGraph::with_function(function);
        let dom = DominatorTree::with_function(function, &cfg);
        Self {
            cfg,
            dom,
            ranges: std::cell::OnceCell::new(),
        }
    }
}

impl CompactedRead {
    pub fn observe(
        self,
        context: &mut Context,
        control: &ReadControl,
    ) -> Result<ObservedRead, NativeCompileError> {
        let words = self
            .operands
            .after_compaction(&context.func)
            .ok_or_else(|| invalid("value compaction lost a certified read operand"))?;
        let f = &context.func;
        let VerifiedRead { address, guard, selector, .. } =
            verify(context, control, self.access, ReadOperands::from_words(words), None, None)
                .map_err(|reason| {
                    eprintln!(
                        "compact-stage: lowered read at {} does not bind {words:?}: {} with {} ({reason})",
                        self.access.source.site, f.dfg.display_inst(self.access.load),
                        f.dfg.display_inst(self.access.guard)
                    );
                    invalid("lowered read changed its address, width or bound")
                })?;
        context.observe_pruning(self.access.load);
        context.observe_load_forwarding(self.access.load);
        let address_use = context.observe_operand(self.access.load, 0, address);
        let bound_use = guard.map(|guard| {
            (guard.inst, context.observe_operand(guard.inst, 0, guard.condition))
        });
        let operands = words.map(|value| context.observe_scoped_value(self.access.load, value));
        let index = IndexFormula::observe(context, self.access.load, selector)
            .ok_or_else(|| invalid("lowered read could not retain its current ordinal"))?;
        Ok(ObservedRead {
            access: self.access,
            address_use,
            bound_use,
            operands,
            index,
            initialized: None,
        })
    }
}

/// Keep the original selector arithmetic independently of removed SSA
/// definitions. Only its exact input words need to survive value selection.
#[derive(Clone)]
pub(super) struct IndexFormula {
    expression: Operand,
    words: BTreeMap<ir::Value, usize>,
}

impl IndexFormula {
    /// Capture the verified byte offset before adjacent-address selection
    /// can discard intermediate additions and multiplications.
    pub(super) fn byte_offset(context: &mut Context, store: ir::Inst, bytes: ir::Value) -> Option<Self> {
        let mut operands = Operands {
            f: &context.func,
            cfg: &context.cfg,
            roots: BTreeMap::new(),
        };
        let expression = operands.index_word(bytes, 12)?;
        Self::observe(context, store, expression)
    }

    pub(super) fn matches_displaced_address(&self, context: &Context, address: ir::Value, delta: i64) -> bool {
        let mut operands = Operands {
            f: &context.func,
            cfg: &context.cfg,
            roots: BTreeMap::new(),
        };
        let Some(expected) = self.selected(context, &mut operands) else { return false };
        let Some(current) = operands.index_word(address, 12) else { return false };
        let actual = Operand::add(current, Operand::Constant(delta));
        linear_address(actual) == linear_address(expected)
    }

    fn observe(context: &mut Context, load: ir::Inst, expression: Operand) -> Option<Self> {
        let mut words = BTreeMap::new();
        map_index_words(&expression, &mut |word| {
            words.entry(word).or_insert_with(|| context.observe_scoped_value(load, word));
            Some(Operand::CurrentWord(word))
        })?;
        Some(Self { expression, words })
    }

    fn selected(&self, context: &Context, operands: &mut Operands<'_>) -> Option<Operand> {
        map_index_words(&self.expression, &mut |word| {
            let observed = context.observed_value(*self.words.get(&word)?)?;
            operands.index_word(observed, 12)
        })
    }
}

fn map_index_words(
    operand: &Operand,
    word: &mut impl FnMut(ir::Value) -> Option<Operand>,
) -> Option<Operand> {
    Some(match operand {
        Operand::CurrentWord(value) => word(*value)?,
        Operand::Constant(value) => Operand::Constant(*value),
        Operand::Add(left, right) => Operand::add(map_index_words(left, word)?, map_index_words(right, word)?),
        Operand::Difference(left, right) => Operand::difference(map_index_words(left, word)?, map_index_words(right, word)?),
        Operand::Minimum(left, right) => {
            Operand::minimum(map_index_words(left, word)?, map_index_words(right, word)?)
        }
        Operand::Mask(value, mask) => Operand::mask(map_index_words(value, word)?, *mask),
        Operand::ShiftRight(value, amount) => {
            Operand::shift_right(map_index_words(value, word)?, i64::from(*amount))
        }
        Operand::ShiftLeft(value, amount) => {
            Operand::shift_left(map_index_words(value, word)?, map_index_words(amount, word)?)
        }
        Operand::Bytes(value, width) => {
            Operand::product(map_index_words(value, word)?, Operand::Constant(i64::from(*width)))
        }
        Operand::Product(left, right) => {
            Operand::product(map_index_words(left, word)?, map_index_words(right, word)?)
        }
        _ => return None,
    })
}

/// A checked read whose exact values are about to move into an ordinary
/// outlined continuation. The region's actual operand mapping rebinds it.
pub(in crate::native_artifact::program::compact) struct CapturedRead {
    access: Access,
    words: [ir::Value; 6],
    selector: Operand,
    leaves: BTreeMap<ir::Value, ir::Value>,
}

impl CapturedRead {
    pub fn original_load(&self) -> ir::Inst {
        self.access.load
    }

    pub fn transfer(
        &self,
        context: &mut Context,
        control: &ReadControl,
        instruction: impl Fn(ir::Inst) -> Option<ir::Inst>,
        word: impl Fn(ir::Value) -> Option<ir::Value>,
    ) -> Result<ObservedRead, NativeCompileError> {
        let missing = || invalid("outlined read lost an exact current row or index binding");
        let mut access = self.access;
        access.load = instruction(access.load).ok_or_else(missing)?;
        access.guard = instruction(access.guard).unwrap_or(access.load);
        let [Some(data), Some(selector), Some(length), Some(rows), Some(columns), Some(physical)] =
            self.words.map(&word)
        else {
            return Err(missing());
        };
        let words = ReadOperands { data, selector, length, rows, columns, physical };
        let mut leaves = BTreeMap::new();
        for (&key, &value) in &self.leaves {
            let local = word(value).ok_or_else(missing)?;
            leaves.insert(key, context.observe_scoped_value(access.load, local));
        }
        let index = IndexFormula { expression: self.selector.clone(), words: leaves };
        let VerifiedRead { address, guard, .. } = verify(context, control, access, words, Some(&index), None)
            .map_err(|reason| {
                eprintln!("compact-stage: outlined indexed read at source site {}: {reason}", access.source.site);
                invalid("outlined read changed its current row, width or bound")
            })?;
        let address_use = context.observe_operand(access.load, 0, address);
        let bound_use = guard.map(|guard| {
            (guard.inst, context.observe_operand(guard.inst, 0, guard.condition))
        });
        let operands = words.words().map(|value| context.observe_scoped_value(access.load, value));
        context.observe_pruning(access.load);
        context.observe_load_forwarding(access.load);
        Ok(ObservedRead { access, address_use, bound_use, operands, index, initialized: None })
    }
}

pub(in crate::native_artifact::program::compact) struct ObservedRead {
    access: Access,
    address_use: usize,
    bound_use: Option<(ir::Inst, usize)>,
    operands: [usize; 6],
    index: IndexFormula,
    initialized: Option<IndexFormula>,
}

impl ObservedRead {
    // A join parameter can become a select during CFG cleanup, after
    // capture. Reapply the same identity while its definition still exists
    // and keep the replacement scoped to this load through selection.
    pub fn observe_join_comparisons(&mut self, context: &mut Context) {
        for index in self.index.words.values_mut() {
            if let Some(word) = context.observed_value(*index)
                .and_then(|value| selected_comparison(&context.func, value))
            {
                *index = context.observe_scoped_value(self.access.load, word);
            }
        }
        // Cleanup can expose a nested minimum in the current row length.
        // Capture its inputs before the egraph replaces the inner select
        // with a union and emits umin for the comparison.
        let Some(length) = context.observed_value(self.operands[2]) else { return };
        if minimum_inputs(&context.func, length).is_some() {
            if !context.cfg.is_valid() {
                context.compute_cfg();
            }
            let mut operands = Operands {
                f: &context.func, cfg: &context.cfg, roots: BTreeMap::new(),
            };
            self.initialized = operands.index_word(length, 12)
                .and_then(|expression| IndexFormula::observe(context, self.access.load, expression));
        }
    }

    pub fn guard_extent(&self, context: &Context) -> Option<ReadExtent> {
        let source = self.access.source;
        // A bound on this particular selector justifies its byte offset
        // only. Other loads behind the same comparison still contribute
        // their own whole-row requirements to the guard optimizer.
        let representable = |elements: u64| elements.checked_mul(u64::from(source.width)).is_some();
        if source.width == 1
            || source.fixed_initialized.is_some_and(representable)
            || source.initialized_selector.is_some_and(|proof| representable(proof.maximum))
        {
            return None;
        }
        let [_, _, length, ..] = self.operands;
        Some(ReadExtent {
            guard: self.bound_use?.0,
            length: context.observed_value(length)?,
            width: source.width,
        })
    }

    pub fn selected_load(&self) -> ir::Inst {
        self.access.load
    }

    pub fn capture_for_outline(&self, context: &Context) -> Option<CapturedRead> {
        context.func.layout.inst_block(self.access.load)?;
        let [Some(data), Some(selector), Some(length), Some(rows), Some(columns), Some(physical)] =
            self.operands.map(|index| context.observed_value(index))
        else { return None; };
        let leaves = self.index.words.iter()
            .map(|(&word, &index)| Some((word, context.observed_value(index)?)))
            .collect::<Option<BTreeMap<_, _>>>()?;
        Some(CapturedRead {
            access: self.access,
            words: [data, selector, length, rows, columns, physical],
            selector: self.index.expression.clone(),
            leaves,
        })
    }

    pub(super) fn forwarded(&self, context: &Context) -> bool {
        let f = &context.func;
        let load = self.access.load;
        context.was_load_forwarded(load)
            && f.srcloc(load) == self.access.marker
            && matches!(f.dfg.inst_args(load), [address]
                if context.observed_value(self.address_use).is_some_and(|expected| f.dfg.try_resolve_aliases(*address) == Some(expected)))
    }

    pub(super) fn pruned(&self, context: &Context) -> bool {
        context.was_pruned_unreachable(self.access.load)
    }

    pub fn marker(&self) -> u32 {
        self.access.marker.bits()
    }

    pub fn bind(&self, context: &Context, control: &ReadControl, load: ir::Inst) -> Option<(SourceRead, Option<ir::Inst>)> {
        if load != self.access.load {
            return None;
        }
        let f = &context.func;
        let [
            Some(data),
            Some(selector),
            Some(length),
            Some(rows),
            Some(columns),
            Some(physical),
        ] = self.operands.map(|index| context.observed_value(index))
        else {
            if context.want_disasm {
                eprintln!("compact-stage: indexed read {} lost one of its scoped operands: {:?}",
                    self.access.source.site, self.operands.map(|index| context.observed_value(index)));
            }
            return None;
        };
        let words = ReadOperands { data, selector, length, rows, columns, physical };
        let VerifiedRead { address, guard, division, .. } = match verify(
            context, control, self.access, words, Some(&self.index), self.initialized.as_ref(),
        ) {
            Ok(proof) => proof,
            Err(reason) => {
                if context.want_disasm {
                    eprintln!("compact-stage: selected indexed read {}: {reason}, {words:?}", self.access.source.site);
                    if reason == "selected byte address uses an unknown word" {
                        eprintln!("compact-stage: source selector {:?} with words {:?}", self.index.expression,
                            self.index.words.iter().map(|(before, &index)| (before, context.observed_value(index))).collect::<Vec<_>>());

                    }
                }
                return None;
            }
        };
        if let (Some((recorded, observed)), Some(selected)) = (self.bound_use, guard)
            && recorded == selected.inst
            && context.observed_value(observed).and_then(|value| comparison_word(f, value))
                != comparison_word(f, selected.condition)
        {
            if context.want_disasm {
                eprintln!("compact-stage: indexed read {} changed the bound witness from {:?} to {}",
                    self.access.source.site, context.observed_value(observed), selected.condition);
            }
            return None;
        }
        if context.observed_value(self.address_use) != f.dfg.try_resolve_aliases(address) {
            if context.want_disasm {
                eprintln!("compact-stage: selected indexed read {} rematerialized {address} from {:?}", self.access.source.site, context.observed_value(self.address_use));
            }
            return None;
        }
        Some((self.access.source, division))
    }
}

struct VerifiedRead {
    address: ir::Value,
    guard: Option<Guard>,
    selector: Operand,
    division: Option<ir::Inst>,
}

fn verify(
    context: &Context,
    control: &ReadControl,
    access: Access,
    words: ReadOperands,
    index: Option<&IndexFormula>,
    initialized: Option<&IndexFormula>,
) -> Result<VerifiedRead, &'static str> {
    let f = &context.func;
    let selected = index.map(|index| (context, index));
    let load_block = f.layout.inst_block(access.load).ok_or("lost its selected load")?;
    if !control.dom.is_reachable(load_block) || f.srcloc(access.load) != access.marker {
        return Err("lost its selected load or marker");
    }
    let InstructionData::Load {
        opcode,
        offset,
        flags,
        ..
    } = f.dfg.insts[access.load]
    else {
        return Err("changed its selected load opcode");
    };
    let width = match opcode {
        Opcode::Uload8 => 1,
        Opcode::Uload16 => 2,
        Opcode::Uload32 => 4,
        Opcode::Load => 8,
        _ => return Err("changed its selected load opcode"),
    };
    if width != access.source.width
        || flags != ir::MemFlags::new()
        || f.dfg.ctrl_typevar(access.load) != types::I64
    {
        return Err("changed its selected load width or flags");
    }
    let &[address] = f.dfg.inst_args(access.load) else {
        return Err("lost its selected load address");
    };
    let mut operands = Operands {
        f,
        cfg: &control.cfg,
        roots: BTreeMap::new(),
    };
    let data = operands.root(words.data).ok_or("lost its current row data")?;
    let length = operands.read_index(words.length, initialized.map(|formula| (context, formula)))
        .ok_or("lost its current initialized length")?;
    let rows = operands.root(words.rows).ok_or("lost its current row count")?;
    let columns = operands.root(words.columns).ok_or("lost its current column count")?;
    let selector = operands.read_index(words.selector, selected)
        .ok_or("lost its selected ordinal")?;
    let zero_based = Operand::add(selector.clone(), Operand::Constant(-1));

    let cfg = &control.cfg;
    let runtime_unit = rows == Operand::Constant(1) || columns == Operand::Constant(1);
    let stride = Operand::Constant(i64::from(width));
    let displacement = Operand::Constant(i64::from(i32::from(offset)));
    let actual_address = |operands: &mut Operands<'_>| {
        let word = operands.selected(address).or_else(|| operands.index_word(address, 24))?;
        Some(linear_address(Operand::add(word, displacement.clone())))
    };
    let direct_address = || linear_address(Operand::add(
        data.clone(), Operand::product(zero_based.clone(), stride.clone()),
    ));
    let contiguous = runtime_unit && (
        operands.selected(words.physical).is_some_and(|word| equivalent(&word, &zero_based))
            || actual_address(&mut operands) == Some(direct_address())
    );
    let (physical, division) = if access.source.linear || contiguous {
        // Recheck the actual address below even when the original matrix
        // translation has disappeared from the selected body.
        (zero_based.clone(), None)
    } else {
        if context.want_disasm {
            let phase = if selected.is_some() { "selected" } else { "lowered" };
            eprintln!(
                "compact-stage: {phase} matrix read {:?}, data {data:?}, initialized {length:?}, selector {selector:?}, ordinal {zero_based:?}, rows {rows:?}, columns {columns:?}, physical {}, load {} width {width} offset {offset}",
                access.source, words.physical, f.dfg.display_inst(access.load),
            );
            let mut block = load_block;
            while let Some(parent) = control.dom.idom(block) {
                if let Some(inst) = f.layout.last_inst(parent)
                    && let Some((condition, _)) = branch(f, inst)
                {
                    eprintln!("compact-stage: dominating {} via {:?}", f.dfg.display_inst(inst), operands.compare(condition));
                }
                block = parent;
            }
        }
        verify_matrix_index(
            &mut operands,
            cfg,
            load_block,
            words.physical,
            zero_based.clone(),
            rows,
            columns,
            context.want_disasm,
        )?
    };
    let bytes = Operand::product(physical, stride);
    let expected = linear_address(Operand::add(data, bytes));
    let actual = actual_address(&mut operands).ok_or("selected byte address uses an unknown word")?;
    if actual != expected {
        if selected.is_some_and(|(context, _)| context.want_disasm) {
            eprintln!("compact-stage: selected address {actual:?}, certified {expected:?}");
            let mut words = vec![address];
            let mut seen = std::collections::BTreeSet::new();
            while let Some(word) = words.pop() {
                if !seen.insert(word) || seen.len() > 16 {
                    continue;
                }
                if let Some(inst) = producer(f, word) {
                    eprintln!("compact-stage: address term {}", f.dfg.display_inst(inst));
                    words.extend(f.dfg.inst_args(inst).iter().rev().copied());
                }
            }
        }
        return Err("selected byte address differs from the current row and ordinal");
    }

    let guard = proves_bound(&mut operands, control, access.guard, access.load, &zero_based, &length);
    if let Some(guard) = guard {
        return Ok(VerifiedRead { address, guard: Some(guard), selector, division });
    }

    // Recheck both sides of an elided comparison. An uncertain row
    // length can only justify its minimum over all reaching paths.
    // The operand is the initialized length captured with this data
    // pointer, never the capacity or the extent of another allocation.
    if let Some((_, high)) = unsigned_ordinal_range(f, control, load_block, &zero_based) {
        let exact = match length {
            Operand::Constant(length) => Some(length as u64),
            _ => selected.and(access.source.fixed_initialized),
        };
        let initialized = exact
            .map(|n| (n, n))
            .or_else(|| unsigned_ordinal_range(f, control, load_block, &length));
        // The smallest row must contain the element. Even the largest
        // row must have a representable byte extent.
        if initialized
            .is_some_and(|(min, max)| high < min && max.checked_mul(u64::from(width)).is_some())
        {
            return Ok(VerifiedRead { address, guard: None, selector, division });
        }
    }

    if selected.is_some() && let Some(source) = access.source.initialized_selector {
        // The selected pointer and full ordinal above have already been
        // rebound to this source operation. A remaining length literal must
        // agree with the lower bound taken over all current row alternatives.
        let compatible = match length {
            Operand::Constant(length) => (length as u64) >= source.initialized,
            _ => true,
        };
        if compatible && source.maximum.checked_mul(u64::from(width)).is_some() {
            return Ok(VerifiedRead { address, guard: None, selector, division });
        }
    }

    // Rerun the bound proof on the retained edge if selection removed
    // the read's first guard after normalizing its one-based selector.
    let mut block = load_block;
    loop {
        let mut incoming = cfg.pred_iter(block);
        if let Some(edge) = incoming.next()
            && incoming.next().is_none()
            && let Some(guard) =
                proves_bound(&mut operands, control, edge.inst, access.load, &zero_based, &length)
        {
            return Ok(VerifiedRead { address, guard: Some(guard), selector, division });
        }
        let Some(parent) = control.dom.idom(block) else { break };
        block = parent;
    }
    if selected.is_some_and(|(context, _)| context.want_disasm) {
        let ordinal_range = unsigned_ordinal_range(f, control, load_block, &zero_based);
        let initialized_range = unsigned_ordinal_range(f, control, load_block, &length);
        eprintln!(
            "compact-stage: read {} requires ordinal {zero_based:?} {ordinal_range:?} below {length:?} {initialized_range:?} at width {width}",
            access.source.site,
        );
        for edge in cfg.pred_iter(load_block) {
            if let Some((condition, destinations)) = branch(f, edge.inst) {
                let comparison = operands.bound_comparison(condition);
                let values = comparison_word(f, condition).and_then(|condition| producer(f, condition))
                    .map(|compare| f.dfg.inst_args(compare).iter().map(|&word| {
                        let producer = producer(f, word).map(|inst| f.dfg.display_inst(inst).to_string());
                        (word, producer)
                    }).collect::<Vec<_>>());
                eprintln!("compact-stage: immediate read guard {} targets {destinations:?}, comparison {comparison:?}, operands {values:?}",
                    f.dfg.display_inst(edge.inst));
            }
        }
    }
    Err("lost the current initialized-length check")
}

fn proves_bound(
    operands: &mut Operands<'_>,
    control: &ReadControl,
    candidate: ir::Inst,
    load: ir::Inst,
    index: &Operand,
    length: &Operand,
) -> Option<Guard> {
    let f = operands.f;
    let (condition, destinations) = branch(f, candidate)?;
    let zero = Operand::Constant(0);
    let starts_at_zero = equivalent(index, &zero);
    // Recheck the success edge against the current initialized row. A
    // selected limit can be the join of several smaller literal bounds.
    let maximum = |bound: &Operand| {
        let Operand::Constant(extent) = length else {
            return None;
        };
        let block = f.layout.inst_block(candidate)?;
        let (_, high) = unsigned_ordinal_range(f, control, block, bound)?;
        Some((high, *extent as u64))
    };
    let within_length = |bound: &Operand| {
        equivalent(bound, length) || maximum(bound).is_some_and(|(high, extent)| high <= extent)
    };
    let covers_index = |bound: &Operand| {
        equivalent(bound, index) || matches!((bound, index),
            (Operand::Constant(bound), Operand::Constant(index)) if (*bound as u64) >= (*index as u64))
    };
    let strictly_within_length =
        |bound: &Operand| maximum(bound).is_some_and(|(high, extent)| high < extent);
    let success = if let Some((test, lhs, rhs)) = operands.bound_comparison(condition) {
        let exactly_nonempty = starts_at_zero
            && (equivalent(&lhs, length) && equivalent(&rhs, &zero)
                || equivalent(&rhs, length) && equivalent(&lhs, &zero));
        match test {
            IntCC::UnsignedLessThan if covers_index(&lhs) && within_length(&rhs) => 0,
            IntCC::UnsignedGreaterThanOrEqual if covers_index(&lhs) && within_length(&rhs) => 1,
            IntCC::UnsignedGreaterThan if covers_index(&rhs) && within_length(&lhs) => 0,
            IntCC::UnsignedLessThanOrEqual if covers_index(&rhs) && within_length(&lhs) => 1,
            // The inclusive limit must leave one initialized element.
            IntCC::UnsignedLessThanOrEqual if covers_index(&lhs) && strictly_within_length(&rhs) => 0,
            IntCC::UnsignedGreaterThan if covers_index(&lhs) && strictly_within_length(&rhs) => 1,
            IntCC::UnsignedGreaterThanOrEqual
                if covers_index(&rhs) && strictly_within_length(&lhs) =>
            {
                0
            }
            IntCC::UnsignedLessThan if covers_index(&rhs) && strictly_within_length(&lhs) => 1,
            IntCC::NotEqual if exactly_nonempty => 0,
            IntCC::Equal if exactly_nonempty => 1,
            _ => return None,
        }
    } else if starts_at_zero && equivalent(&operands.selected(condition)?, length) {
        0
    } else {
        return None;
    };
    let good = destinations[success];
    (good != destinations[1 - success]
        && only_predecessor(&control.cfg, good, candidate)
        && f.layout.entry_block() != Some(good)
        && control.dom.dominates(good, load, &f.layout))
    .then_some(Guard { inst: candidate, condition })
}

pub(in crate::native_artifact::program::compact) fn same_selected_word(
    f: &ir::Function, cfg: &ControlFlowGraph, first: ir::Value, second: ir::Value,
) -> bool {
    let comparison = f.dfg.try_resolve_aliases(first).zip(f.dfg.try_resolve_aliases(second));
    if comparison.is_some_and(|(first, second)| first == second) {
        return true;
    }
    if [first, second].into_iter().any(|word| f.dfg.value_type(word) != types::I64) {
        return false;
    }
    let mut words = Operands { f, cfg, roots: BTreeMap::new() };
    words.index_word(first, 12).zip(words.index_word(second, 12))
        .is_some_and(|(first, second)| equivalent(&first, &second))
}

fn equivalent(a: &Operand, b: &Operand) -> bool {
    a == b || linear_address(a.clone()) == linear_address(b.clone())
}

/// Selection may distribute a fixed element width over the one-based bias,
/// or use repeated additions for a scale. Compare those same address terms.
pub(super) fn linear_address(operand: Operand) -> (i64, BTreeMap<Operand, i64>) {
    fn collect(
        operand: Operand,
        scale: i64,
        constant: &mut i64,
        terms: &mut BTreeMap<Operand, i64>,
    ) {
        match operand {
            Operand::Constant(value) => {
                *constant = constant.wrapping_add(value.wrapping_mul(scale))
            }
            Operand::Add(a, b) => {
                collect(*a, scale, constant, terms);
                collect(*b, scale, constant, terms);
            }
            Operand::Difference(a, b) => {
                collect(*a, scale, constant, terms);
                collect(*b, scale.wrapping_neg(), constant, terms);
            }
            Operand::Bytes(value, width) => {
                collect(
                    *value,
                    scale.wrapping_mul(i64::from(width)),
                    constant,
                    terms,
                );
            }
            term => {
                let coefficient = terms.entry(term).or_default();
                *coefficient = coefficient.wrapping_add(scale);
            }
        }
    }
    let mut constant = 0;
    let mut terms = BTreeMap::new();
    collect(operand, 1, &mut constant, &mut terms);
    terms.retain(|_, scale| *scale != 0);
    (constant, terms)
}

/// Adjacent stores can reuse a preceding address and move the distance
/// between elements into the instruction displacement. Normalize both
/// byte addresses against the same current row and scalar inputs.
pub(super) fn same_indexed_address(
    context: &Context,
    data: ir::Value,
    bytes: ir::Value,
    formula: Option<&IndexFormula>,
    address: ir::Value,
    displacement: i32,
) -> Option<()> {
    let mut operands = Operands {
        f: &context.func,
        cfg: &context.cfg,
        roots: BTreeMap::new(),
    };
    let pointer = operands.root(data)?;
    let offset = match formula {
        Some(formula) => formula.selected(context, &mut operands)?,
        None => operands.index_word(bytes, 12)?,
    };
    let expected = Operand::add(pointer, offset);
    let actual = Operand::add(
        operands.index_word(address, 12)?,
        Operand::Constant(i64::from(displacement)),
    );
    let expected = linear_address(expected);
    let actual = linear_address(actual);
    if actual != expected {
        eprintln!("compact-stage: selected indexed address {actual:?} differs from {expected:?}");
        return None;
    }
    Some(())
}

fn unsigned_ordinal_range(
    f: &ir::Function,
    control: &ReadControl,
    load_block: ir::Block,
    ordinal: &Operand,
) -> Option<(u64, u64)> {
    let (constant, terms) = linear_address(ordinal.clone());
    let mut low = i128::from(constant);
    let mut high = low;
    for (term, factor) in terms {
        let (min, max) = match term {
            Operand::Mask(_, mask) => (0, mask as u64),
            Operand::ShiftRight(_, amount) => (0, u64::MAX >> amount),
            // Guard elimination can leave a select or a joined block
            // parameter. Include every reachable incoming alternative.
            Operand::CurrentWord(value) => control
                .ranges
                .get_or_init(|| GuardRanges::selected(f, &control.cfg, &control.dom))
                .range_at(f, &control.cfg, &control.dom, load_block, value),
            _ => (0, u64::MAX),
        };
        let a = i128::from(min) * i128::from(factor);
        let b = i128::from(max) * i128::from(factor);
        low = low.checked_add(a.min(b))?;
        high = high.checked_add(a.max(b))?;
    }
    Some((u64::try_from(low).ok()?, u64::try_from(high).ok()?))
}

struct Operands<'a> {
    f: &'a ir::Function,
    cfg: &'a ControlFlowGraph,
    roots: BTreeMap<ir::Value, Operand>,
}

fn minimum_inputs(f: &ir::Function, value: ir::Value) -> Option<[ir::Value; 2]> {
    match f.dfg.insts[producer(f, value)?] {
        InstructionData::Binary { opcode: Opcode::Umin, args } => Some(args),
        InstructionData::Ternary { opcode: Opcode::Select, args: [condition, yes, no] } => {
            let bit = producer(f, condition).and_then(|inst| asserted_comparison(f, inst))
                .map_or(condition, |(_, bit)| bit);
            (unsigned_minimum(f, bit, yes, no) == Some(true)).then_some([yes, no])
        }
        _ => None,
    }
}

impl Operands<'_> {
    fn root(&mut self, value: ir::Value) -> Option<Operand> {
        let value = self.f.dfg.try_resolve_aliases(value)?;
        if let Some(operand) = self.roots.get(&value) {
            return Some(operand.clone());
        }
        let operand = match Operand::selected_in(self.f, self.cfg, value, &BTreeMap::new()) {
            Some(literal @ (Operand::Constant(_) | Operand::StaticAddress(_))) => literal,
            _ => Operand::CurrentWord(value),
        };
        self.roots.insert(value, operand.clone());
        Some(operand)
    }

    // Both scalar reads and packs retain the expression verified before
    // selection. An optimized guard and load can agree on a wrong index.
    // Rebind only the original leaves, never infer a new base from the load.
    fn read_index(
        &mut self,
        word: ir::Value,
        selected: Option<(&Context, &IndexFormula)>,
    ) -> Option<Operand> {
        match selected {
            Some((context, index)) => index.selected(context, self),
            None => self.index_word(word, 12),
        }
    }

    fn index_word(&mut self, base: ir::Value, depth: u8) -> Option<Operand> {
        let f = self.f;
        let base = f.dfg.try_resolve_aliases(base)?;
        if f.dfg.value_type(base) != types::I64 {
            return None;
        }
        if let Some(root) = self.roots.get(&base) {
            return Some(root.clone());
        }
        let Some(remaining) = depth.checked_sub(1) else {
            return self.root(base);
        };
        if let ValueDef::Param(block, lane) = f.dfg.value_def(base) {
            let word = if let Some(input) = uniform_block_argument(f, self.cfg, block, lane)
                && input != base
            {
                self.index_word(input, remaining)
            } else {
                self.paired_mask(block, lane)
            };
            if let Some(word) = word {
                self.roots.insert(base, word.clone());
                return Some(word);
            }
        }
        // Keep opaque inputs as current SSA words. Trace modular arithmetic
        // and exact literal masks so selection can rematerialize the same index.
        let data = match f.dfg.value_def(base) {
            ValueDef::Result(inst, 0) => Some(f.dfg.insts[inst]),
            _ => None,
        };
        let word = match data {
            Some(InstructionData::Binary {
                opcode: Opcode::Iadd | Opcode::UaddOverflow,
                args: [a, b],
            }) => Operand::add(
                self.index_word(a, remaining)?,
                self.index_word(b, remaining)?,
            ),
            Some(InstructionData::Unary {
                opcode: Opcode::Ineg,
                arg,
            }) => Operand::difference(Operand::Constant(0), self.index_word(arg, remaining)?),
            Some(InstructionData::Binary { opcode: Opcode::Umin, .. }
                | InstructionData::Ternary { opcode: Opcode::Select, .. }) => {
                if let Some([a, b]) = minimum_inputs(f, base) {
                    Operand::minimum(self.index_word(a, remaining)?, self.index_word(b, remaining)?)
                } else if let Some(word) = selected_comparison(f, base) {
                    self.index_word(word, remaining)?
                } else {
                    return self.root(base);
                }
            }
            Some(InstructionData::Binary { opcode: Opcode::Isub, args: [a, b] }) => {
                Operand::difference(self.index_word(a, remaining)?, self.index_word(b, remaining)?)
            }
            Some(InstructionData::BinaryImm64 { opcode: Opcode::IaddImm, arg, imm }) => {
                Operand::add(self.index_word(arg, remaining)?, Operand::Constant(imm.bits()))
            }
            Some(InstructionData::Binary { opcode: Opcode::Imul, args: [a, b] }) => {
                Operand::product(self.index_word(a, remaining)?, self.index_word(b, remaining)?)
            }
            Some(InstructionData::BinaryImm64 { opcode: Opcode::ImulImm, arg, imm }) => {
                Operand::product(self.index_word(arg, remaining)?, Operand::Constant(imm.bits()))
            }
            Some(InstructionData::Binary { opcode: Opcode::Ishl, args: [value, amount] }) => {
                Operand::shift_left(self.index_word(value, remaining)?, self.index_word(amount, remaining)?)
            }
            Some(InstructionData::BinaryImm64 { opcode: Opcode::IshlImm, arg, imm }) => {
                Operand::shift_left(self.index_word(arg, remaining)?, Operand::Constant(imm.bits()))
            }
            Some(InstructionData::Binary { opcode: Opcode::Ushr, args: [value, amount] }) => {
                let Operand::Constant(amount) = self.index_word(amount, remaining)?
                else { return self.root(base) };
                Operand::shift_right(self.index_word(value, remaining)?, amount)
            }
            Some(InstructionData::BinaryImm64 { opcode: Opcode::UshrImm, arg, imm }) => {
                Operand::shift_right(self.index_word(arg, remaining)?, imm.bits())
            }
            Some(InstructionData::Binary { opcode: Opcode::Band, args: [a, b] }) => {
                match (self.index_word(a, remaining)?, self.index_word(b, remaining)?) {
                    (Operand::Constant(mask), word) | (word, Operand::Constant(mask)) => Operand::mask(word, mask),
                    _ => return self.root(base),
                }
            }
            Some(InstructionData::BinaryImm64 { opcode: Opcode::BandImm, arg, imm }) => {
                Operand::mask(self.index_word(arg, remaining)?, imm.bits())
            }
            _ => return self.root(base),
        };
        self.roots.insert(base, word.clone());
        Some(word)
    }

    fn paired_mask(&self, block: ir::Block, lane: usize) -> Option<Operand> {
        let f = self.f;
        let incoming = incoming_block_arguments(f, self.cfg, block, lane)
            .map(|(from, value)| Some((from, value?)))
            .collect::<Option<Vec<_>>>()?;
        if incoming.len() < 2 {
            return None;
        }
        for (other, &current) in f.dfg.block_params(block).iter().enumerate() {
            let Some(root) = self.roots.get(&current) else { continue };
            if other == lane || f.dfg.value_type(current) != types::I64 {
                continue;
            }
            let source = incoming_block_arguments(f, self.cfg, block, other).collect::<Vec<_>>();
            if source.len() != incoming.len() || !source.iter().zip(&incoming).all(|(a, b)| a.0 == b.0) {
                continue;
            }
            let pairs = source.iter().zip(&incoming).map(|(&(_, value), &(_, masked))| {
                Some((f.dfg.try_resolve_aliases(value?)?, f.dfg.try_resolve_aliases(masked)?))
            }).collect::<Option<Vec<_>>>();
            let Some(pairs) = pairs else { continue };
            let mask = pairs.iter().find_map(|&(value, masked)| masking_word(f, value, masked));
            let Some(mask) = mask else { continue };
            let exact = pairs.iter().all(|&(value, masked)| {
                masking_word(f, value, masked) == Some(mask)
                    || exact_integer(f, value).zip(exact_integer(f, masked))
                        .is_some_and(|(value, masked)| value & mask as u64 == masked)
            });
            if exact {
                return Some(Operand::mask(root.clone(), mask));
            }
        }
        None
    }

    fn selected(&self, value: ir::Value) -> Option<Operand> {
        Operand::selected_in(self.f, self.cfg, value, &self.roots)
    }

    fn compare(&self, condition: ir::Value) -> Option<(IntCC, Operand, Operand)> {
        let inst = producer(self.f, comparison_word(self.f, condition)?)?;
        match self.f.dfg.insts[inst] {
            InstructionData::IntCompare {
                opcode: Opcode::Icmp,
                cond,
                args: [a, b],
            } => Some((cond, self.selected(a)?, self.selected(b)?)),
            InstructionData::IntCompareImm {
                opcode: Opcode::IcmpImm,
                cond,
                arg,
                imm,
            } => Some((cond, self.selected(arg)?, Operand::Constant(imm.bits()))),
            _ => None,
        }
    }

    fn bound_comparison(&mut self, condition: ir::Value) -> Option<(IntCC, Operand, Operand)> {
        let f = self.f;
        let inst = producer(f, comparison_word(f, condition)?)?;
        let inst = asserted_comparison(f, inst)
            .and_then(|(_, bit)| producer(f, bit))
            .unwrap_or(inst);
        match f.dfg.insts[inst] {
            InstructionData::IntCompare { opcode: Opcode::Icmp, cond, args: [a, b] } => {
                Some((cond, self.index_word(a, 12)?, self.index_word(b, 12)?))
            }
            InstructionData::IntCompareImm { opcode: Opcode::IcmpImm, cond, arg, imm } => {
                Some((cond, self.index_word(arg, 12)?, Operand::Constant(imm.bits())))
            }
            _ => None,
        }
    }

    fn unit(&self, comparison: ir::Value) -> Option<Operand> {
        let (test, left, right) = self.compare(comparison)?;
        if test != IntCC::Equal {
            return None;
        }
        match (left, right) {
            (Operand::Constant(1), value) | (value, Operand::Constant(1)) => Some(value),
            // Selection can move an additive bias to the literal side.
            // On i64 words, x == c iff x + (1 - c) == 1 modulo 2^64.
            (Operand::Constant(c), value) | (value, Operand::Constant(c)) => {
                Some(Operand::add(value, Operand::Constant(1i64.wrapping_sub(c))))
            }
            _ => None,
        }
    }
}

// Selection can erase select(widened_cmp == 1, 1, 0). Keep the exact
// widened SSA word, never a noncanonical input or an inverted predicate.
fn selected_comparison(f: &ir::Function, value: ir::Value) -> Option<ir::Value> {
    let InstructionData::Ternary {
        opcode: Opcode::Select,
        args: [condition, yes, no],
    } = f.dfg.insts[producer(f, value)?] else {
        return None;
    };
    if f.dfg.value_type(value) != types::I64
        || exact_integer(f, yes) != Some(1)
        || exact_integer(f, no) != Some(0)
    {
        return None;
    }
    let (word, _) = asserted_comparison(f, producer(f, condition)?)?;
    (f.dfg.value_type(word) == types::I64).then_some(word)
}

// A comparison to one is an identity only for a proven zero-or-one word.
// Keep the widened word for the address and the predicate for a branch.
fn asserted_comparison(f: &ir::Function, inst: ir::Inst) -> Option<(ir::Value, ir::Value)> {
    let asserted = match f.dfg.insts[inst] {
        InstructionData::IntCompare {
            opcode: Opcode::Icmp,
            cond: IntCC::Equal,
            args: [a, b],
        } => {
            if exact_integer(f, b) == Some(1) {
                Some(a)
            } else if exact_integer(f, a) == Some(1) {
                Some(b)
            } else {
                None
            }
        }
        InstructionData::IntCompareImm {
            opcode: Opcode::IcmpImm,
            cond: IntCC::Equal,
            arg,
            imm,
        } if imm.bits() == 1 => Some(arg),
        _ => None,
    };
    let word = f.dfg.try_resolve_aliases(asserted?)?;
    let bit = widened_integer_comparison(f, word, |value| f.dfg.try_resolve_aliases(value))?;
    Some((word, bit))
}

fn masking_word(f: &ir::Function, current: ir::Value, masked: ir::Value) -> Option<i64> {
    if f.dfg.value_type(masked) != types::I64 {
        return None;
    }
    let same = |arg| f.dfg.try_resolve_aliases(arg) == Some(current);
    match f.dfg.insts[producer(f, masked)?] {
        InstructionData::BinaryImm64 { opcode: Opcode::BandImm, arg, imm } if same(arg) => Some(imm.bits()),
        InstructionData::Binary { opcode: Opcode::Band, args: [left, right] } if same(left) => {
            exact_integer(f, right).map(|word| word as i64)
        }
        InstructionData::Binary { opcode: Opcode::Band, args: [left, right] } if same(right) => {
            exact_integer(f, left).map(|word| word as i64)
        }
        _ => None,
    }
}

fn verify_matrix_index(
    operands: &mut Operands<'_>,
    cfg: &ControlFlowGraph,
    load_block: ir::Block,
    physical: ir::Value,
    zero_based: Operand,
    rows: Operand,
    columns: Operand,
    trace: bool,
) -> Result<(Operand, Option<ir::Inst>), &'static str> {
    let f = operands.f;
    let failed = |predicate| {
        if trace {
            eprintln!("compact-stage: matrix index {physical} failed: {predicate}");
        }
        predicate
    };
    let physical = f.dfg.try_resolve_aliases(physical).ok_or_else(|| failed("unresolved physical index"))?;
    let ValueDef::Param(join, lane) = f.dfg.value_def(physical) else {
        return Err(failed("physical matrix index is not a join parameter"));
    };
    let incoming = incoming_block_arguments(f, cfg, join, lane).collect::<Vec<_>>();
    if trace {
        eprintln!("compact-stage: matrix join {join} lane {lane} arguments {incoming:?}");
    }
    let [(first, first_arg), (second, second_arg)] = incoming.as_slice() else {
        return Err(failed("matrix index requires exactly two predecessors"));
    };
    let [first_arg, second_arg] = [
        first_arg.ok_or_else(|| failed("first matrix predecessor lost its index"))?,
        second_arg.ok_or_else(|| failed("second matrix predecessor lost its index"))?,
    ];
    let current_index = |value| operands.selected(value).is_some_and(|word| equivalent(&word, &zero_based));
    let (fast, slow, translated) = match (current_index(first_arg), current_index(second_arg)) {
        (true, false) => (first, second, second_arg),
        (false, true) => (second, first, first_arg),
        _ => return Err(failed("matrix shortcut must carry the current ordinal on exactly one edge")),
    };
    let fast_tail = f.layout.last_inst(*fast).ok_or_else(|| failed("missing shortcut terminator"))?;
    let slow_tail = f.layout.last_inst(*slow).ok_or_else(|| failed("missing general terminator"))?;
    let (condition, [unit, general]) = branch(f, fast_tail).ok_or_else(|| failed("missing matrix shortcut branch"))?;
    if unit != join
        || general != *slow
        || unit == general
        || !only_predecessor(cfg, general, fast_tail)
        || f.dfg.insts[slow_tail].opcode() != Opcode::Jump
    {
        return Err(failed("matrix shortcut does not control the general path"));
    }
    let InstructionData::Binary {
        opcode: Opcode::Bor,
        args: [left, right],
    } = f.dfg.insts[producer(f, condition).ok_or_else(|| failed("missing unit test"))?]
    else {
        return Err(failed("matrix shortcut needs either unit dimension"));
    };
    let pair = [
        operands.unit(left).ok_or_else(|| failed("left dimension lacks a unit test"))?,
        operands.unit(right).ok_or_else(|| failed("right dimension lacks a unit test"))?,
    ];
    if pair != [rows.clone(), columns.clone()] && pair != [columns.clone(), rows.clone()] {
        return Err(failed("matrix shortcut tests different dimensions"));
    }

    // The general edge computes column + (ordinal - column * rows) * columns.
    let InstructionData::Binary {
        opcode: Opcode::Iadd,
        args,
    } = f.dfg.insts[producer(f, translated).ok_or_else(|| failed("missing matrix translation"))?]
    else {
        return Err(failed("matrix translation has no sum"));
    };
    let (column, ordinal) = args.into_iter().find_map(|value| {
        let InstructionData::Binary { opcode: Opcode::Udiv, args: [n, d] } =
            f.dfg.insts[producer(f, value)?] else { return None };
        (current_index(n) && operands.selected(d) == Some(rows.clone())).then_some((value, n))
    }).ok_or_else(|| failed("matrix quotient changed its ordinal or divisor"))?;
    // An in-bounds ordinal implies a nonempty matrix and hence nonzero
    // rows. Only the exact quotient on the edge into this load shares
    // that proof. Hoisted divisions need an independent nonzero guard.
    let division = producer(f, column).filter(|&inst| {
        join == load_block && f.layout.inst_block(inst) == Some(general)
            && rows != Operand::Constant(0)
    });
    let ordinal = operands.selected(ordinal).ok_or_else(|| failed("unknown matrix ordinal"))?;
    let column = operands.root(column).ok_or_else(|| failed("unknown matrix quotient"))?;
    let row = Operand::difference(ordinal, Operand::product(column.clone(), rows));
    let expected = Operand::add(column.clone(), Operand::product(row.clone(), columns));
    let actual = operands.selected(translated).ok_or_else(|| failed("unknown physical matrix index"))?;
    if trace {
        eprintln!("compact-stage: matrix quotient {column:?}, remainder {row:?}, expected {expected:?}, actual {actual:?}, guarded division {division:?}");
    }
    if !equivalent(&actual, &expected) {
        return Err(failed("matrix remainder or row stride changed"));
    }
    Ok((operands.root(physical).ok_or_else(|| failed("unknown matrix join"))?, division))
}

fn producer(f: &ir::Function, value: ir::Value) -> Option<ir::Inst> {
    match f.dfg.value_def(f.dfg.try_resolve_aliases(value)?) {
        ValueDef::Result(inst, 0) => Some(inst),
        _ => None,
    }
}

fn comparison_word(f: &ir::Function, word: ir::Value) -> Option<ir::Value> {
    let word = f.dfg.try_resolve_aliases(word)?;
    let comparison = producer(f, word).and_then(|inst| {
        masked_integer_comparison(f, &f.dfg.insts[inst], |value| f.dfg.try_resolve_aliases(value))
    });
    Some(comparison.unwrap_or(word))
}

fn branch(f: &ir::Function, inst: ir::Inst) -> Option<(ir::Value, [ir::Block; 2])> {
    f.layout.inst_block(inst)?;
    let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[inst] else {
        return None;
    };
    Some((arg, blocks.map(|call| call.block(&f.dfg.value_lists))))
}

fn only_predecessor(cfg: &ControlFlowGraph, block: ir::Block, from: ir::Inst) -> bool {
    let mut predecessors = cfg.pred_iter(block);
    predecessors.next().is_some_and(|edge| edge.inst == from) && predecessors.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{
        ir::{AbiParam, InstBuilder, MemFlags},
        settings::{Configurable, Flags},
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[derive(Clone, Copy)]
    enum Change {
        None,
        Row,
        Selector,
        BoundLength,
        Width,
        LostBound,
        MatrixColumns,
        MatrixSplit,
        Rectangular,
        UnitRows,
        ShiftedColumnCheck(i64),
        NegatedRow(i64),
        SelectedBit(bool, i64, i64),
        JoinedBit(bool, i64, i64),
        SelectedLength(i64),
        GuardedOffset(i64, bool),
        GuardedExtent(bool),
        Static(i64, i64),
        Reused,
        Nonempty(u64),
        AffineLength,
        Masked(bool),
        LoadedByte,
        JoinedIndex(i64, i64, i64),
        WidenedByte(bool),
        ShiftedLength,
        TightBound(u64),
        InclusiveBound(u64),
        InclusiveChoice(i64),
        MinimumLength(u64),
        ClippedLength,
    }

    fn value(ordinal: u32) -> NativeMatchValue {
        use serde::de::value::{Error, U32Deserializer};
        // SAFETY: The test ordinals remain local coordinates of this synthetic recipe.
        unsafe {
            NativeMatchValue::from_build_owned_image_reader(U32Deserializer::<Error>::new(ordinal))
        }
        .unwrap()
    }

    fn source(width: u8, linear: bool) -> SourceRead {
        SourceRead {
            site: 0,
            scope: Some(7),
            row: RowVersion {
                value: value(10),
                at: 0,
            },
            selector: RowVersion {
                value: value(11),
                at: 0,
            },
            output: value(12),
            width,
            linear,
            fixed_initialized: None,
            initialized_selector: None,
        }
    }

    fn fixture(
        linear: bool,
        width: u8,
        change: Change,
        cc: cranelift_codegen::isa::CallConv,
    ) -> (Context, ReadAnchor, ir::Block) {
        let proof = source(width, linear);
        let marker = ir::SourceLoc::new(0xc040_0027);
        let mut context = Context::new();
        context.func.signature.call_conv = cc;
        context.func.signature.params = vec![AbiParam::new(types::I64); 8];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        let good = b.create_block();
        let bad = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [
            data,
            other_data,
            selector,
            other_selector,
            length,
            other_length,
            rows,
            columns,
        ] = b.block_params(entry).try_into().unwrap();
        // One-based ordinal 6 on three rows and five columns has quotient
        // one, remainder two and physical element 11, not 5.
        let (rows, columns, length, selector) = if matches!(change, Change::Rectangular) {
            (
                b.ins().iconst(types::I64, 3),
                b.ins().iconst(types::I64, 5),
                b.ins().iconst(types::I64, 15),
                b.ins().iconst(types::I64, 6),
            )
        } else {
            (rows, columns, length, selector)
        };
        let rows = if matches!(change, Change::UnitRows) {
            b.ins().iconst(types::I64, 1)
        } else {
            rows
        };
        let (columns, length) = if matches!(change, Change::ShiftedColumnCheck(_)) {
            let extent = b.ins().iadd_imm(columns, 2);
            (extent, extent)
        } else {
            (columns, length)
        };
        let mut reselected = None;
        let (selector, length) = match change {
            Change::SelectedLength(other) => {
                let short = b.ins().iconst(types::I64, other);
                let long = b.ins().iconst(types::I64, 15);
                let extent = b.ins().select(other_selector, short, long);
                let initialized = b.ins().iadd_imm(extent, 2);
                (b.ins().iconst(types::I64, 2), initialized)
            }
            Change::GuardedExtent(bounded) => {
                let read = b.create_block();
                let minimum = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, length, 547);
                let admit = if bounded {
                    let fits = b.ins().icmp_imm(
                        IntCC::UnsignedLessThanOrEqual, length, (u64::MAX / u64::from(width)) as i64,
                    );
                    b.ins().band(minimum, fits)
                } else {
                    minimum
                };
                b.ins().brif(admit, read, &[], bad, &[]);
                b.switch_to_block(read);
                (b.ins().iconst(types::I64, 259), length)
            }
            Change::GuardedOffset(minimum, bypass) => {
                let start = b.create_block();
                let admitted = b.create_block();
                let bounded = b.create_block();
                let read = b.create_block();
                if bypass {
                    b.ins().brif(other_selector, start, &[], read, &[]);
                } else {
                    b.ins().jump(start, &[]);
                }
                b.switch_to_block(start);
                let long = b
                    .ins()
                    .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, length, minimum);
                let fits_bytes = b.ins().icmp_imm(
                    IntCC::UnsignedLessThanOrEqual,
                    length,
                    (u64::MAX / 4) as i64,
                );
                let admissible = b.ins().band(long, fits_bytes);
                b.ins().brif(admissible, admitted, &[], bad, &[]);
                b.switch_to_block(admitted);
                let offset = b.ins().iadd_imm(other_length, -3);
                let fits = b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThanOrEqual, offset, 255);
                b.ins().brif(fits, bounded, &[], bad, &[]);
                b.switch_to_block(bounded);
                let stop = b.ins().iadd_imm(other_length, -2);
                let within = b.ins().icmp(IntCC::UnsignedLessThan, selector, stop);
                b.ins().brif(within, read, &[], bad, &[]);
                b.switch_to_block(read);
                (b.ins().iadd_imm(selector, 4), length)
            }
            Change::NegatedRow(ordinal) => (b.ins().iconst(types::I64, ordinal + 1), length),
            Change::SelectedBit(comparison, check, fallback)
            | Change::JoinedBit(comparison, check, fallback) => {
                let bit = if comparison {
                    b.ins()
                        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, selector, 9)
                } else {
                    b.ins().ireduce(types::I8, selector)
                };
                let word = b.ins().uextend(types::I64, bit);
                let test = b.ins().icmp_imm(IntCC::Equal, word, check);
                let yes = b.ins().iconst(types::I64, 1);
                let no = b.ins().iconst(types::I64, fallback);
                let selected = if matches!(change, Change::JoinedBit(..)) {
                    let left = b.create_block();
                    let right = b.create_block();
                    let join = b.create_block();
                    let parameter = b.append_block_param(join, types::I64);
                    b.ins().brif(test, left, &[], right, &[]);
                    b.switch_to_block(left);
                    b.ins().jump(join, &[yes.into()]);
                    b.switch_to_block(right);
                    b.ins().jump(join, &[no.into()]);
                    b.switch_to_block(join);
                    parameter
                } else {
                    reselected = Some(b.ins().iadd_imm(word, 8));
                    b.ins().select(test, yes, no)
                };
                (b.ins().iadd_imm(selected, 9), length)
            }
            Change::Static(ordinal, initialized) => (
                b.ins().iconst(types::I64, ordinal),
                b.ins().iconst(types::I64, initialized),
            ),
            Change::Reused => {
                let checked = b.create_block();
                let earlier = b.ins().icmp(IntCC::UnsignedLessThan, selector, length);
                b.ins().brif(earlier, checked, &[], bad, &[]);
                b.switch_to_block(checked);
                (b.ins().iadd_imm(selector, 1), length)
            }
            Change::Nonempty(ordinal) => (b.ins().iconst(types::I64, ordinal as i64), length),
            Change::AffineLength => (selector, b.ins().iadd_imm(length, 2)),
            Change::WidenedByte(comparison) => {
                let byte = if comparison {
                    b.ins()
                        .icmp(IntCC::SignedGreaterThan, selector, other_selector)
                } else {
                    b.ins().ireduce(types::I8, selector)
                };
                let ordinal = b.ins().uextend(types::I64, byte);
                (b.ins().iadd_imm(ordinal, 1), b.ins().iconst(types::I64, 2))
            }
            Change::JoinedIndex(direct, first, second) => {
                let other = b.create_block();
                let joined = b.create_block();
                let ordinal = b.append_block_param(joined, types::I64);
                let direct = b.ins().iconst(types::I64, direct);
                b.ins().brif(selector, joined, &[direct.into()], other, &[]);
                b.switch_to_block(other);
                let first = b.ins().iconst(types::I64, first);
                let second = b.ins().iconst(types::I64, second);
                let selected = b.ins().select(other_selector, first, second);
                b.ins().jump(joined, &[selected.into()]);
                b.switch_to_block(joined);
                (b.ins().iadd_imm(ordinal, 1), b.ins().iconst(types::I64, 3))
            }
            Change::LoadedByte => {
                let byte = b.ins().uload8(types::I64, MemFlags::new(), other_data, 0);
                (b.ins().iadd_imm(byte, 1), b.ins().iconst(types::I64, 256))
            }
            Change::TightBound(_) => (selector, b.ins().iconst(types::I64, 256)),
            Change::InclusiveChoice(_) => (
                b.ins().iadd_imm(selector, 1),
                b.ins().iconst(types::I64, 17),
            ),
            Change::InclusiveBound(_) => (
                b.ins().iadd_imm(selector, 1),
                b.ins().iconst(types::I64, 259),
            ),
            Change::ClippedLength => {
                let shorter = b.ins().icmp(IntCC::UnsignedLessThan, length, other_length);
                let flag = b.ins().uextend(types::I64, shorter);
                let shorter = b.ins().icmp_imm(IntCC::Equal, flag, 1);
                let clipped = b.ins().select(shorter, length, other_length);
                let shorter = b.ins().icmp(IntCC::UnsignedLessThan, clipped, other_selector);
                let flag = b.ins().uextend(types::I64, shorter);
                let one = b.ins().iconst(types::I64, 1);
                let shorter = b.ins().icmp(IntCC::Equal, flag, one);
                (selector, b.ins().select(shorter, clipped, other_selector))
            }
            Change::MinimumLength(_) => (b.ins().iconst(types::I64, 8), length),
            Change::ShiftedLength => {
                let one = b.ins().iconst(types::I64, 1);
                let count = b.ins().band_imm(length, 63);
                (selector, b.ins().ishl(one, count))
            }
            Change::Masked(_) => {
                let narrowed = b.ins().band_imm(selector, 0xffff_ffff);
                let ordinal = b.ins().band_imm(narrowed, 65535);
                let scaled = b.ins().imul_imm(ordinal, 2);
                (b.ins().iadd_imm(scaled, 2), length)
            }
            _ => (selector, length),
        };
        let index = b.ins().iadd_imm(selector, -1);
        let limit = match change {
            Change::BoundLength => other_length,
            Change::TightBound(bound) => b.ins().iconst(types::I64, bound as i64),
            _ => length,
        };
        let valid = if let Change::InclusiveBound(bound) = change {
            let ordinal = b.block_params(entry)[2];
            let bounded = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, ordinal, bound as i64);
            let carried = b.ins().uextend(types::I64, bounded);
            b.ins().icmp_imm(IntCC::Equal, carried, 1)
        } else if let Change::InclusiveChoice(high) = change {
            let low = b.ins().iconst(types::I64, 7);
            let high = b.ins().iconst(types::I64, high);
            let upper = b.ins().select(other_selector, low, high);
            let ordinal = b.block_params(entry)[2];
            b.ins().icmp(IntCC::UnsignedLessThanOrEqual, ordinal, upper)
        } else if let Change::MinimumLength(bound) = change {
            b.ins().icmp_imm(IntCC::UnsignedGreaterThan, length, bound as i64)
        } else if matches!(change, Change::Nonempty(_)) {
            b.ins().icmp_imm(IntCC::NotEqual, limit, 0)
        } else {
            b.ins().icmp(IntCC::UnsignedLessThan, index, limit)
        };
        let guard = if matches!(
            change,
            Change::LostBound | Change::SelectedLength(_) | Change::GuardedOffset(..)
        ) {
            b.ins().jump(good, &[])
        } else {
            b.ins().brif(valid, good, &[], bad, &[])
        };
        b.switch_to_block(good);
        let address_index = match change {
            Change::Selector => b.ins().iadd_imm(other_selector, -1),
            Change::SelectedBit(..) => reselected.unwrap(),
            Change::Masked(changed) => {
                let original = b.block_params(entry)[2];
                let mask = b.ins().iconst(types::I64, if changed { 65534 } else { 65535 });
                let ordinal = b.ins().band(original, mask);
                let scaled = b.ins().ishl_imm(ordinal, 1);
                b.ins().iadd_imm(scaled, 1)
            }
            _ => index,
        };
        let physical = if linear {
            address_index
        } else {
            let general = b.create_block();
            let selected = b.create_block();
            b.append_block_param(selected, types::I64);
            let one_row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
            let column_test = if matches!(change, Change::MatrixSplit) {
                rows
            } else {
                columns
            };
            let one_column = if let Change::ShiftedColumnCheck(literal) = change {
                let unshifted = b.block_params(entry)[7];
                b.ins().icmp_imm(IntCC::Equal, unshifted, literal)
            } else {
                b.ins().icmp_imm(IntCC::Equal, column_test, 1)
            };
            let contiguous = b.ins().bor(one_row, one_column);
            b.ins()
                .brif(contiguous, selected, &[address_index.into()], general, &[]);
            b.switch_to_block(general);
            let column = b.ins().udiv(address_index, rows);
            let consumed = b.ins().imul(column, rows);
            let row = if matches!(change, Change::NegatedRow(_)) {
                b.ins().ineg(consumed)
            } else {
                b.ins().isub(address_index, consumed)
            };
            let row_stride = if matches!(change, Change::MatrixColumns) {
                rows
            } else {
                columns
            };
            let row = b.ins().imul(row, row_stride);
            let translated = b.ins().iadd(row, column);
            b.ins().jump(selected, &[translated.into()]);
            b.switch_to_block(selected);
            b.block_params(selected)[0]
        };
        let selected_base = if matches!(change, Change::Row) {
            other_data
        } else {
            data
        };
        let bytes = b.ins().imul_imm(physical, i64::from(width));
        let address = b.ins().iadd(selected_base, bytes);
        b.set_srcloc(marker);
        let loaded = match if matches!(change, Change::Width) {
            2
        } else {
            width
        } {
            1 => b.ins().uload8(types::I64, MemFlags::new(), address, 0),
            2 => b.ins().uload16(types::I64, MemFlags::new(), address, 0),
            4 => b.ins().uload32(MemFlags::new(), address, 0),
            8 => b.ins().load(types::I64, MemFlags::new(), address, 0),
            _ => unreachable!(),
        };
        let ValueDef::Result(load, 0) = b.func.dfg.value_def(loaded) else {
            unreachable!()
        };
        b.ins().return_(&[loaded]);
        b.switch_to_block(bad);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero]);
        b.seal_all_blocks();
        b.finalize();
        let anchor = ReadAnchor::capture(
            proof,
            marker,
            load,
            guard,
            ReadOperands {
                data,
                selector,
                length,
                rows,
                columns,
                physical,
            },
        );
        (context, anchor, entry)
    }

    fn observe(
        mut context: Context,
        anchor: ReadAnchor,
    ) -> Result<(Context, ObservedRead), NativeCompileError> {
        let compacted = anchor.before_compaction(&context.func)?;
        context.func.dfg.compact_values();
        let control = ReadControl::new(&context.func);
        let witness = compacted.observe(&mut context, &control)?;
        Ok((context, witness))
    }

    #[test]
    fn recipe_binds_the_exact_current_source_values() {
        let proof = source(4, true);
        let action = Recipe::Read {
            column: None,
            source: proof.row.value,
            index: proof.selector.value,
            output: proof.output,
        };
        assert!(proof.verify_recipe(&[action]).is_ok());
        let two_axes = Recipe::Read {
            source: proof.row.value,
            index: proof.selector.value,
            column: Some(proof.selector.value),
            output: proof.output,
        };
        assert!(proof.verify_recipe(&[two_axes]).is_err());
        let wrong = Recipe::Read {
            column: None,
            source: proof.selector.value,
            index: proof.row.value,
            output: proof.output,
        };
        assert!(proof.verify_recipe(&[wrong]).is_err());
    }

    #[test]
    fn read_refuses_swapped_operands_width_and_lost_bound() {
        for change in [
            Change::Row,
            Change::Selector,
            Change::BoundLength,
            Change::Width,
            Change::LostBound,
        ] {
            let (context, anchor, _) =
                fixture(true, 4, change, cranelift_codegen::isa::CallConv::SystemV);
            assert!(observe(context, anchor).is_err());
        }
        for change in [Change::MatrixColumns, Change::MatrixSplit] {
            let (context, anchor, _) =
                fixture(false, 1, change, cranelift_codegen::isa::CallConv::SystemV);
            assert!(observe(context, anchor).is_err());
        }
    }

    #[test]
    fn read_and_bound_survive_compaction_and_ordinary_optimization() {
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(Flags::new(flags))
            .unwrap();
        for (linear, width) in [(true, 1), (true, 2), (true, 4), (true, 8), (false, 1)] {
            let (context, anchor, entry) =
                fixture(linear, width, Change::None, isa.default_call_conv());
            let (context, witness) = observe(context, anchor).unwrap();
            assert!(witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_some());
            let mut context = context.clone_for_recompile();
            context
                .optimize(isa.as_ref(), &mut Default::default())
                .unwrap();
            assert!(
                witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_some(),
                "width {width}, linear {linear}: {}",
                context.func.display(),
            );
            let wrong = context.func.dfg.block_params(entry)[1];
            context.func.dfg.inst_args_mut(witness.access.load)[0] = wrong;
            assert!(witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_none());
        }
    }
    #[test]
    fn a_join_folded_after_capture_keeps_only_a_proven_comparison_word() {
        use crate::native_artifact::{
            codegen::common::scalar_selects, program::codegen::cfg_cleanup::linear_blocks,
        };
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        for (change, identity) in [
            (Change::JoinedBit(true, 1, 0), true),
            (Change::JoinedBit(true, 0, 0), false),
            (Change::JoinedBit(true, 1, 2), false),
            (Change::JoinedBit(false, 1, 0), false),
        ] {
            let (context, anchor, _) = fixture(false, 4, change, isa.default_call_conv());
            let (mut context, mut witness) = observe(context, anchor).unwrap();
            assert_eq!(scalar_selects::optimize(&mut context.func), 1);
            assert_eq!(linear_blocks::merge(&mut context.func), 1);
            let captured = witness.index.words.clone();
            witness.observe_join_comparisons(&mut context);
            assert_eq!(captured != witness.index.words, identity);
            if identity {
                context.flowgraph();
                context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
                let control = ReadControl::new(&context.func);
                assert!(witness.bind(&context, &control, witness.access.load).is_some());
            }
        }
    }

    #[test]
    fn selected_matrix_address_rechecks_the_ordinal_after_simplification() {
        for (change, valid) in [
            (Change::NegatedRow(0), true),
            (Change::NegatedRow(1), false),
            (Change::SelectedBit(true, 1, 0), true),
            (Change::SelectedBit(true, 0, 0), false),
            (Change::SelectedBit(true, 1, 2), false),
            (Change::SelectedBit(false, 1, 0), false),
        ] {
            let (context, anchor, _) =
                fixture(false, 4, change, cranelift_codegen::isa::CallConv::SystemV);
            let bound = observe(context, anchor).is_ok_and(|(context, witness)| {
                let control = ReadControl::new(&context.func);
                witness
                    .bind(&context, &control, witness.access.load)
                    .is_some()
            });
            assert_eq!(bound, valid);
        }
    }

    #[test]
    fn shifted_column_check_requires_the_exact_unit_comparison() {
        for (literal, valid) in [(-1, true), (0, false), (-2, false)] {
            let (context, anchor, _) = fixture(
                false,
                8,
                Change::ShiftedColumnCheck(literal),
                cranelift_codegen::isa::CallConv::SystemV,
            );
            assert_eq!(
                observe(context, anchor).is_ok(),
                valid,
                "unshifted value {literal}"
            );
        }
    }

    #[test]
    fn runtime_unit_rows_accept_the_emitter_matrix_split() {
        let (context, anchor, _) = fixture(
            false, 1, Change::UnitRows, cranelift_codegen::isa::CallConv::SystemV,
        );
        let (context, witness) = observe(context, anchor).unwrap();
        let control = ReadControl::new(&context.func);
        assert!(witness.bind(&context, &control, witness.access.load).is_some());
    }

    #[test]
    fn selected_operand_mutations_fail_even_at_the_same_read_site() {
        let (context, anchor, entry) = fixture(
            true,
            4,
            Change::None,
            cranelift_codegen::isa::CallConv::SystemV,
        );
        let (context, witness) = observe(context, anchor).unwrap();
        let load = witness.access.load;
        let guard = witness.access.guard;

        let mut wrong_row = context.clone_for_recompile();
        let f = &mut wrong_row.func;
        let data = f.dfg.block_params(entry)[0];
        let replacement = f.dfg.block_params(entry)[1];
        let address = producer(f, f.dfg.inst_args(load)[0]).unwrap();
        let operand = f
            .dfg
            .inst_args_mut(address)
            .iter_mut()
            .find(|word| **word == data)
            .unwrap();
        *operand = replacement;
        assert!(witness.bind(&wrong_row, &ReadControl::new(&wrong_row.func), load).is_none());

        let mut wrong_selector = context.clone_for_recompile();
        let f = &mut wrong_selector.func;
        let other_selector = f.dfg.block_params(entry)[3];
        let (condition, _) = branch(f, guard).unwrap();
        let compare = producer(f, condition).unwrap();
        f.dfg.inst_args_mut(compare)[0] = other_selector;
        assert!(witness.bind(&wrong_selector, &ReadControl::new(&wrong_selector.func), load).is_none());

        let mut wrong_width = context.clone_for_recompile();
        let f = &mut wrong_width.func;
        let address = f.dfg.inst_args(load)[0];
        f.dfg
            .replace(load)
            .uload16(types::I64, MemFlags::new(), address, 0);
        assert!(witness.bind(&wrong_width, &ReadControl::new(&wrong_width.func), load).is_none());

        let mut lost_bound = context;
        let f = &mut lost_bound.func;
        let (_, [good, _]) = branch(f, guard).unwrap();
        f.dfg.replace(guard).jump(good, &[]);
        assert!(witness.bind(&lost_bound, &ReadControl::new(&lost_bound.func), load).is_none());
    }

    #[test]
    fn elided_static_bound_keeps_the_current_row_and_address_displacement() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(true, 4, Change::Static(2, 7), cc);
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let load = witness.access.load;
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_some());

        let mut stale_row = context.clone_for_recompile();
        let f = &mut stale_row.func;
        let wrong = f.dfg.block_params(entry)[1];
        let addr = producer(f, f.dfg.inst_args(load)[0]).unwrap();
        let right = f.dfg.block_params(entry)[0];
        let data = f.dfg.inst_args_mut(addr).iter_mut().find(|operand| **operand == right).unwrap();
        *data = wrong;
        assert!(witness.bind(&stale_row, &ReadControl::new(&stale_row.func), load).is_none());

        let address = context.func.dfg.inst_args(load)[0];
        context.func.dfg.replace(load).uload32(MemFlags::new(), address, 4);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_none());

        for selector in [0, 8] {
            let (context, anchor, _) = fixture(true, 4, Change::Static(selector, 7), cc);
            let (mut context, witness) = observe(context, anchor).unwrap();
            let guard = witness.access.guard;
            let (_, [good, _]) = branch(&context.func, guard).unwrap();
            context.func.dfg.replace(guard).jump(good, &[]);
            assert!(
                witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_none(),
            );
        }
    }

    #[test]
    fn masked_ordinal_uses_the_exact_source_extent_after_guard_elision() {
        let (context, mut anchor, _) = fixture(
            true, 2, Change::Masked(false), cranelift_codegen::isa::CallConv::SystemV,
        );
        anchor.access.source.fixed_initialized = Some(131_072);
        let (mut context, mut witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let load = witness.access.load;
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        let control = ReadControl::new(&context.func);
        assert!(witness.bind(&context, &control, load).is_some());
        for insufficient in [None, Some(131_071), Some(u64::MAX)] {
            witness.access.source.fixed_initialized = insufficient;
            assert!(witness.bind(&context, &control, load).is_none());
        }
    }

    #[test]
    fn selected_inclusive_limits_must_all_fall_below_the_initialized_length() {
        for (bound, safe) in [(15, true), (16, true), (17, false), (-1, false)] {
            let (context, anchor, _) = fixture(
                true,
                4,
                Change::InclusiveChoice(bound),
                cranelift_codegen::isa::CallConv::SystemV,
            );
            assert_eq!(
                observe(context, anchor).is_ok(),
                safe,
                "inclusive maximum {bound}"
            );
        }
    }

    #[test]
    fn widened_inclusive_guard_proves_the_exact_read_extent() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        for (bound, valid) in [(257, true), (258, true), (259, false), (u64::MAX, false)] {
            let (context, anchor, _) = fixture(true, 4, Change::InclusiveBound(bound), cc);
            assert_eq!(observe(context, anchor).is_ok(), valid, "inclusive bound {bound}");
        }
    }

    #[test]
    fn selected_constant_guard_cannot_exceed_the_initialized_row() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        for (bound, valid) in [(16, true), (256, true), (257, false)] {
            let (context, anchor, _) = fixture(true, 1, Change::TightBound(bound), cc);
            assert_eq!(observe(context, anchor).is_ok(), valid);
        }
    }

    #[test]
    fn a_selected_extent_must_cover_the_read_on_every_path_without_wrapping() {
        for (other, safe) in [(0, true), (7, true), (-1, false), (-2, false), (-3, false)] {
            let (context, anchor, _) = fixture(
                true,
                8,
                Change::SelectedLength(other),
                cranelift_codegen::isa::CallConv::SystemV,
            );
            assert_eq!(
                observe(context, anchor).is_ok(),
                safe,
                "other length {other}"
            );
        }
    }

    #[test]
    fn read_guard_elision_also_requires_a_representable_byte_extent() {
        use crate::native_artifact::codegen::common::unsigned_guard_facts::optimize_with_ranges;
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        for (width, bounded, removed) in [(4, false, 0), (4, true, 1), (1, false, 1)] {
            let (context, anchor, _) = fixture(true, width, Change::GuardedExtent(bounded), cc);
            let (mut context, read) = observe(context, anchor).unwrap();
            let extents = read.guard_extent(&context).into_iter().collect::<Vec<_>>();
            assert_eq!(optimize_with_ranges(&mut context, &[], true, true, &extents), removed);
            let control = ReadControl::new(&context.func);
            assert!(read.bind(&context, &control, read.selected_load()).is_some());
        }
    }

    #[test]
    fn a_safe_offset_cannot_discharge_a_shared_dynamic_row_guard() {
        use crate::native_artifact::codegen::common::unsigned_guard_facts::optimize_with_ranges;
        use cranelift_codegen::cursor::{Cursor, FuncCursor};

        for width in [4, 8] {
            for bounded in [false, true] {
                for share in [false, true] {
                    let (mut context, mut narrow, _) = fixture(
                        true, width, Change::GuardedExtent(bounded),
                        cranelift_codegen::isa::CallConv::SystemV,
                    );
                    narrow.access.source.initialized_selector = InitializedSelector::prove(1, 259, 547);
                    let mut accesses = Vec::new();
                    if share {
                        // A second physical load consumes the same guard and current
                        // length. Only the first has an independent selector proof.
                        let load = narrow.access.load;
                        let address = context.func.dfg.inst_args(load)[0];
                        let mut cursor = FuncCursor::new(&mut context.func).at_inst(load);
                        let other = if width == 4 {
                            cursor.ins().uload32(MemFlags::new(), address, 0)
                        } else {
                            cursor.ins().load(types::I64, MemFlags::new(), address, 0)
                        };
                        let ValueDef::Result(inst, 0) = context.func.dfg.value_def(other) else {
                            unreachable!()
                        };
                        let marker = ir::SourceLoc::new(0xc040_0028);
                        context.func.set_srcloc(inst, marker);
                        let mut source = narrow.access.source;
                        source.initialized_selector = None;
                        source.site = 1;
                        source.output = value(13);
                        accesses.push(ReadAnchor::capture(
                            source, marker, inst, narrow.access.guard, narrow.operands,
                        ));
                    }
                    accesses.push(narrow);
                    let compacted: Vec<_> = accesses.into_iter()
                        .map(|read| read.before_compaction(&context.func).unwrap()).collect();
                    context.func.dfg.compact_values();
                    let control = ReadControl::new(&context.func);
                    let reads: Vec<_> = compacted.into_iter()
                        .map(|read| read.observe(&mut context, &control).unwrap()).collect();
                    let bound = |context: &Context| {
                        let control = ReadControl::new(&context.func);
                        reads.iter().all(|r| r.bind(context, &control, r.selected_load()).is_some())
                    };
                    assert!(bound(&context));
                    let extents: Vec<_> = reads.iter()
                        .filter_map(|read| read.guard_extent(&context)).collect();
                    assert_eq!(extents.len(), usize::from(share));
                    let removed = optimize_with_ranges(&mut context, &[], true, true, &extents);
                    assert_eq!(removed, usize::from(!share || bounded), "width {width}, bounded {bounded}, share {share}");
                    assert!(bound(&context));
                    if share && !bounded {
                        // Counterfactual: lose the whole-row consumer's requirement.
                        // The narrow access still verifies, but its peer must fail.
                        assert_eq!(optimize_with_ranges(&mut context, &[], true, true, &[]), 1);
                        let control = ReadControl::new(&context.func);
                        for (index, read) in reads.iter().enumerate() {
                            assert_eq!(read.bind(&context, &control, read.selected_load()).is_some(), index == 1);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn offset_bounds_and_row_minimum_must_both_dominate_the_load() {
        // (limit - 3) <= 255 and i < (limit - 2) give i + 3 <= 258.
        for (minimum, bypass, safe) in [(259, false, true), (258, false, false), (547, true, false)]
        {
            let (context, anchor, _) = fixture(
                true,
                4,
                Change::GuardedOffset(minimum, bypass),
                cranelift_codegen::isa::CallConv::SystemV,
            );
            assert_eq!(
                observe(context, anchor).is_ok(),
                safe,
                "length >= {minimum}, bypass {bypass}"
            );
        }
    }

    #[test]
    fn selected_bound_keeps_both_inputs_of_each_unsigned_minimum() {
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        for width in [4, 8] {
            let (context, anchor, entry) =
                fixture(true, width, Change::ClippedLength, isa.default_call_conv());
            let (mut context, mut read) = observe(context, anchor).unwrap();
            read.observe_join_comparisons(&mut context);
            context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
            let binds = |context: &Context| {
                read.bind(context, &ReadControl::new(&context.func), read.selected_load()).is_some()
            };
            assert!(binds(&context), "{}", context.func.display());

            let f = &context.func;
            let (condition, _) = branch(f, read.access.guard).unwrap();
            let compare = producer(f, condition).unwrap();
            let limit = f.dfg.inst_args(compare)[1];
            let outer = producer(f, limit).unwrap();
            let inner = f.dfg.inst_args(outer).iter().find_map(|&arg| producer(f, arg)).unwrap();
            let stale = f.dfg.block_params(entry)[1];
            for inst in [outer, inner] {
                assert_eq!(f.dfg.insts[inst].opcode(), Opcode::Umin);
                for lane in [0, 1] {
                    let mut changed = context.clone_for_recompile();
                    changed.func.dfg.inst_args_mut(inst)[lane] = stale;
                    assert!(!binds(&changed));
                }
                let mut signed = context.clone_for_recompile();
                let &[a, b] = f.dfg.inst_args(inst) else { unreachable!() };
                signed.func.dfg.replace(inst).smin(a, b);
                assert!(!binds(&signed));
            }
        }
    }

    #[test]
    fn selected_minimum_length_covers_the_current_constant_ordinal() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        for (minimum_exclusive, valid) in [(6, false), (7, true), (31, true)] {
            let (context, anchor, _) = fixture(true, 1, Change::MinimumLength(minimum_exclusive), cc);
            assert_eq!(observe(context, anchor).is_ok(), valid);
        }
    }

    #[test]
    fn paired_mask_requires_each_incoming_current_word() {
        let mut f = ir::Function::new();
        f.signature.params.extend([AbiParam::new(types::I64); 3]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut f, &mut frontend);
        let [entry, nonzero, join] = core::array::from_fn(|_| b.create_block());
        let current = b.append_block_param(join, types::I64);
        let masked = b.append_block_param(join, types::I64);
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [test, value, stale]: [_; 3] = b.block_params(entry).try_into().unwrap();
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().brif(test, nonzero, &[], join, &[zero.into(), zero.into()]);
        b.switch_to_block(nonzero);
        let narrowed = b.ins().band_imm(value, 0xffff_ffff);
        let predecessor = b.ins().jump(join, &[value.into(), narrowed.into()]);
        b.switch_to_block(join);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let selected = |f: &ir::Function| {
            let cfg = ControlFlowGraph::with_function(f);
            let mut words = Operands {
                f, cfg: &cfg, roots: BTreeMap::from([(current, Operand::CurrentWord(current))]),
            };
            words.index_word(masked, 12)
        };
        assert_eq!(selected(&f), Some(Operand::mask(Operand::CurrentWord(current), 0xffff_ffff)));
        f.dfg.replace(predecessor).jump(join, &[stale.into(), narrowed.into()]);
        assert_eq!(selected(&f), Some(Operand::CurrentWord(masked)));
    }

    #[test]
    fn rematerialized_shifted_length_keeps_the_current_count() {
        use cranelift_codegen::cursor::{Cursor, FuncCursor};
        let (context, anchor, entry) = fixture(
            true, 8, Change::ShiftedLength, cranelift_codegen::isa::CallConv::SystemV,
        );
        let (context, witness) = observe(context, anchor).unwrap();
        let f = &context.func;
        let (test, _) = branch(f, witness.access.guard).unwrap();
        let compare = producer(f, test).unwrap();
        let [_, _, _, _, current, other, _, _]: [_; 8] = f.dfg.block_params(entry).try_into().unwrap();
        for (amount, matches) in [(current, true), (other, false)] {
            let mut body = context.clone_for_recompile();
            let mut cursor = FuncCursor::new(&mut body.func).at_inst(compare);
            let one = cursor.ins().iconst(types::I64, 1);
            let length = cursor.ins().ishl(one, amount);
            body.func.dfg.inst_args_mut(compare)[1] = length;
            assert_eq!(witness.bind(&body, &ReadControl::new(&body.func), witness.access.load).is_some(), matches);
        }
    }

    #[test]
    fn only_a_proved_boolean_can_index_a_two_element_row_without_a_guard() {
        for comparison in [true, false] {
            let (context, anchor, _) = fixture(
                true,
                1,
                Change::WidenedByte(comparison),
                cranelift_codegen::isa::CallConv::SystemV,
            );
            let (mut context, witness) = observe(context, anchor).unwrap();
            let guard = witness.access.guard;
            let (_, [good, _]) = branch(&context.func, guard).unwrap();
            context.func.dfg.replace(guard).jump(good, &[]);
            let control = ReadControl::new(&context.func);
            assert_eq!(
                witness
                    .bind(&context, &control, witness.access.load)
                    .is_some(),
                comparison
            );
        }
    }

    #[test]
    fn guard_elision_checks_every_incoming_index_and_select_arm() {
        for (indices, safe) in [
            ((2, 1, 0), true),
            ((3, 1, 0), false),
            ((2, 3, 0), false),
            ((2, 1, 3), false),
            ((2, -1, 0), false),
        ] {
            let (a, b, c) = indices;
            let (context, anchor, _) = fixture(
                true,
                1,
                Change::JoinedIndex(a, b, c),
                cranelift_codegen::isa::CallConv::SystemV,
            );
            let (mut context, witness) = observe(context, anchor).unwrap();
            let guard = witness.access.guard;
            let (_, [good, _]) = branch(&context.func, guard).unwrap();
            context.func.dfg.replace(guard).jump(good, &[]);
            let selected = ReadControl::new(&context.func);
            assert_eq!(
                witness
                    .bind(&context, &selected, witness.access.load)
                    .is_some(),
                safe,
                "incoming indexes {indices:?}"
            );
        }
    }

    #[test]
    fn guard_elision_depends_on_the_actual_unsigned_load_width() {
        let (context, anchor, entry) = fixture(
            true, 4, Change::LoadedByte, cranelift_codegen::isa::CallConv::SystemV,
        );
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let checked = witness.access.load;
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), checked).is_some());

        let f = &mut context.func;
        let byte = f.layout.block_insts(entry).find(|&inst| f.dfg.insts[inst].opcode() == Opcode::Uload8)
            .unwrap();
        let address = f.dfg.inst_args(byte)[0];
        f.dfg.replace(byte).uload16(types::I64, MemFlags::new(), address, 0);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), checked).is_none());
    }

    #[test]
    fn a_nonempty_current_row_only_bounds_its_first_element() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        for ordinal in [1, 2] {
            let (context, anchor, _) = fixture(true, 4, Change::Nonempty(ordinal), cc);
            assert_eq!(observe(context, anchor).is_ok(), ordinal == 1);
        }
    }

    #[test]
    fn rematerialized_length_must_come_from_the_same_current_row() {
        use cranelift_codegen::cursor::{Cursor, FuncCursor};
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(true, 1, Change::AffineLength, cc);
        let (parent, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let (condition, _) = branch(&parent.func, guard).unwrap();
        let comparison = producer(&parent.func, condition).unwrap();
        let &[_, _, _, _, current, stale, ..] = parent.func.dfg.block_params(entry) else {
            unreachable!();
        };
        for (base, accepted) in [(current, true), (stale, false)] {
            let mut body = parent.clone_for_recompile();
            let mut cursor = FuncCursor::new(&mut body.func).at_inst(comparison);
            let one = cursor.ins().iadd_imm(base, 1);
            let length = cursor.ins().iadd_imm(one, 1);
            let InstructionData::IntCompare { args, .. } = &mut body.func.dfg.insts[comparison]
            else {
                unreachable!();
            };
            args[1] = length;
            let control = ReadControl::new(&body.func);
            assert_eq!(witness.bind(&body, &control, witness.selected_load()).is_some(), accepted);
        }
    }

    #[test]
    fn outlined_read_requires_the_same_captured_row_and_index() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(true, 4, Change::None, cc);
        let (parent, witness) = observe(context, anchor).unwrap();
        let captured = witness.capture_for_outline(&parent).unwrap();
        let controls = ReadControl::new(&parent.func);

        let mut body = Context::for_function(parent.func.clone());
        let transferred = captured.transfer(&mut body, &controls, Some, Some).unwrap();
        assert_eq!(transferred.selected_load(), witness.selected_load());
        assert!(transferred.bind(&body, &controls, transferred.selected_load()).is_some());

        let [data, other_data, selector, other_selector, length, other_length, ..] =
            parent.func.dfg.block_params(entry)
        else { unreachable!() };
        for (&from, &to) in [(data, other_data), (selector, other_selector), (length, other_length)] {
            let mut body = Context::for_function(parent.func.clone());
            let changed = |value| Some(if value == from { to } else { value });
            assert!(captured.transfer(&mut body, &controls, Some, changed).is_err());
        }
    }

    #[test]
    fn absent_read_requires_a_recorded_reachability_proof() {
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(
            cranelift_codegen::settings::builder(),
        )).unwrap();
        let (context, anchor, _) = fixture(true, 4, Change::None, isa.default_call_conv());
        let (mut context, witness) = observe(context, anchor).unwrap();
        let load = witness.selected_load();
        assert!(!witness.pruned(&context));

        let mut removed = context.clone_for_recompile();
        removed.func.layout.remove_inst(load);
        assert!(!witness.pruned(&removed));

        let guard = witness.access.guard;
        let (_, [_, failing]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(failing, &[]);
        context.compute_flowgraph_and_cleanup(isa.as_ref()).unwrap();
        assert!(witness.pruned(&context));
        assert!(witness.pruned(&context.clone_for_recompile()));
    }

    #[test]
    fn redundant_load_requires_the_current_address_and_alias_forwarding() {
        use cranelift_codegen::cursor::{Cursor, FuncCursor};

        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();

        for same_row in [true, false] {
            let (context, anchor, entry) = fixture(true, 4, Change::None, isa.default_call_conv());
            let (mut context, witness) = observe(context, anchor).unwrap();
            let load = witness.selected_load();
            let other_row = context.func.dfg.block_params(entry)[1];
            let address = context.func.dfg.inst_args(load)[0];
            let mut cursor = FuncCursor::new(&mut context.func).at_inst(load);
            cursor.ins().uload32(MemFlags::new(), if same_row { address } else { other_row }, 0);
            context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
            assert_eq!(witness.forwarded(&context), same_row);
            if same_row {
                let mut changed = context.clone_for_recompile();
                changed.func.dfg.inst_args_mut(load)[0] = other_row;
                assert!(!witness.forwarded(&changed));
            }
        }
    }

    #[test]
    fn rematerialized_read_keeps_the_exact_mask_and_current_index() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        for changed in [false, true] {
            let (context, anchor, _) = fixture(true, 4, Change::Masked(changed), cc);
            assert_eq!(observe(context, anchor).is_ok(), !changed);
        }
    }

    #[test]
    fn rectangular_read_covers_the_current_row_and_exact_byte_offset() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        for width in [4, 8] {
            let (mut context, anchor, entry) = fixture(false, width, Change::Rectangular, cc);
            context.want_disasm = true;
            let (mut context, read) = observe(context, anchor).unwrap();
            let load = read.selected_load();
            let bind = |context: &Context| read.bind(context, &ReadControl::new(&context.func), load);
            let (_, Some(division)) = bind(&context).expect("verified non-square read") else {
                panic!("missing division on the general edge")
            };
            let original = context.func.dfg.inst_args(division)[0];
            let stale = context.func.dfg.block_params(entry)[3];
            context.func.dfg.inst_args_mut(division)[0] = stale;
            assert!(bind(&context).is_none());
            context.func.dfg.inst_args_mut(division)[0] = original;
            let InstructionData::Load { offset, .. } = &mut context.func.dfg.insts[load] else {
                unreachable!()
            };
            *offset = i32::from(width).into();
            assert!(bind(&context).is_none());
        }
    }

    #[test]
    fn only_the_current_bounded_matrix_translation_covers_a_division() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(false, 4, Change::None, cc);
        let (mut context, read) = observe(context, anchor).unwrap();
        let bind = |context: &Context| {
            read.bind(context, &ReadControl::new(&context.func), read.selected_load())
        };
        let (_, Some(division)) = bind(&context).unwrap() else { panic!("missing matrix quotient") };
        let original = context.func.dfg.inst_args(division)[1];
        let stale = context.func.dfg.block_params(entry)[7];
        context.func.dfg.inst_args_mut(division)[1] = stale;
        assert!(bind(&context).is_none());
        context.func.dfg.inst_args_mut(division)[1] = original;
        let guard = context.func.layout.last_inst(entry).unwrap();
        context.func.layout.remove_inst(division);
        context.func.layout.insert_inst(division, guard);
        assert!(bind(&context).unwrap().1.is_none());
    }

    #[test]
    fn matrix_read_rechecks_both_paths_with_the_rewritten_one_based_selector() {
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        let (context, anchor, entry) = fixture(false, 1, Change::Reused, isa.default_call_conv());
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
        let load = witness.access.load;
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_some());

        let f = &mut context.func;
        let earlier = f.layout.last_inst(entry).unwrap();
        let (condition, _) = branch(f, earlier).unwrap();
        let compare = producer(f, condition).unwrap();
        let stale_length = f.dfg.block_params(entry)[5];
        f.dfg.inst_args_mut(compare)[1] = stale_length;
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_none());
    }

    #[test]
    fn the_length_check_survives_a_one_bit_branch_test() {
        use cranelift_codegen::cursor::{Cursor, FuncCursor};

        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(true, 4, Change::Reused, cc);
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);

        let earlier = context.func.layout.last_inst(entry).unwrap();
        let (condition, _) = branch(&context.func, earlier).unwrap();
        let tested = FuncCursor::new(&mut context.func).at_inst(earlier)
            .ins().band_imm(condition, 1);
        let InstructionData::Brif { arg, .. } = &mut context.func.dfg.insts[earlier] else {
            unreachable!()
        };
        *arg = tested;
        let load = witness.selected_load();
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_some());

        let test = producer(&context.func, tested).unwrap();
        context.func.dfg.replace(test).band_imm(condition, 2);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_none());
    }

    #[test]
    fn reused_bound_requires_the_exact_selector_and_current_initialized_length() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(true, 4, Change::Reused, cc);
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let load = witness.access.load;
        let earlier = context.func.layout.last_inst(entry).unwrap();
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_some());

        for (operand, wrong_word) in [(0, 3), (1, 5)] {
            let mut changed = context.clone_for_recompile();
            let f = &mut changed.func;
            let wrong = f.dfg.block_params(entry)[wrong_word];
            let (condition, _) = branch(f, earlier).unwrap();
            let compare = producer(f, condition).unwrap();
            f.dfg.inst_args_mut(compare)[operand] = wrong;
            assert!(witness.bind(&changed, &ReadControl::new(&changed.func), load).is_none());
        }
    }
}
