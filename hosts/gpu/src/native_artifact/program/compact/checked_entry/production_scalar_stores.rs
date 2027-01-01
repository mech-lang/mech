//! Exact initialized-byte coverage for little-endian appends.
use super::{
    invalid, production_marks,
    production_operands::Operand,
    production_reads::{IndexFormula, linear_address},
    production_values::Words,
};
use crate::native_artifact::{
    NativeCompileError, program::{codegen::cfg_cleanup::exact_integer, compact::checked_traversals::OutlineProjection},
};
use cranelift_codegen::{
    Context,
    flowgraph::ControlFlowGraph,
    ir::{self, Endianness, InstructionData, MemFlags, Opcode, ValueDef},
};
use std::{collections::BTreeMap, ops::Range};

#[path = "scalar_store_bits.rs"]
mod bits;
#[path = "scalar_store_paths.rs"]
mod paths;

pub(in crate::native_artifact::program::compact) struct ScalarStores<W> {
    pub site: u32,
    stores: Vec<(usize, ir::Inst)>,
    finish: ir::Block,
    range: Option<(ir::Block, ir::Inst)>,
    native_width: Option<u8>,
    pub(super) private: bool,
    words: W,
}

impl<W> ScalarStores<W> {
    fn map<T>(self, transform: impl FnOnce(W) -> Option<T>) -> Result<ScalarStores<T>, NativeCompileError> {
        Ok(ScalarStores {
            site: self.site,
            stores: self.stores,
            finish: self.finish,
            range: self.range,
            native_width: self.native_width,
            private: self.private,
            words: transform(self.words)
                .ok_or_else(|| invalid("scalar append lost its current data, prefix or value"))?,
        })
    }
}

impl ScalarStores<[ir::Value; 4]> {
    pub fn capture(
        function: &mut ir::Function,
        site: u32,
        words: [ir::Value; 4],
        emitted: Range<usize>,
        finish: ir::Block,
        range: Option<(ir::Block, ir::Inst)>,
    ) -> Result<Self, NativeCompileError> {
        let mut stores = Vec::new();
        for index in emitted {
            let index = u32::try_from(index).map_err(|_| invalid("scalar append store index overflows"))?;
            let inst = ir::Inst::from_u32(index);
            if function.dfg.insts[inst].opcode().can_store() {
                let marker = production_marks::scalar_store(site, stores.len())
                    .ok_or_else(|| invalid("scalar append store identity is out of range"))?;
                function.set_srcloc(inst, marker);
                stores.push((stores.len(), inst));
            }
        }
        Ok(Self { site, stores, finish, range, native_width: None, private: false, words })
    }

    pub fn capture_replacement(
        function: &mut ir::Function, site: u32, words: [ir::Value; 4],
        emitted: Range<usize>, finish: ir::Block, width: u8, private: bool,
    ) -> Result<Self, NativeCompileError> {
        let mut stores = Self::capture(function, site, words, emitted, finish, None)?;
        if stores.stores.len() != 1 || !matches!(width, 1 | 2 | 4 | 8) {
            return Err(invalid("indexed replacement changed its single native-width store"));
        }
        stores.native_width = Some(width);
        stores.private = private;
        if private {
            let marker = production_marks::private_replacement(site)
                .ok_or_else(|| invalid("private replacement exceeds its source marker range"))?;
            function.set_srcloc(stores.stores[0].1, marker);
        }
        Ok(stores)
    }

    pub fn before_compaction(self, f: &ir::Function) -> Result<ScalarStores<Words<4>>, NativeCompileError> {
        self.map(|words| Words::before_compaction(f, words))
    }
}

pub(in crate::native_artifact::program::compact) struct StoreObservations {
    words: Vec<[usize; 3]>,
    count: usize,
    native: Option<(i32, [usize; 2])>,
    byte_offset: Option<IndexFormula>,
    exact_bytes: BTreeMap<ir::Inst, ByteStore<usize>>,
}

#[derive(Clone, Copy)]
struct ByteStore<T> {
    footprint: (u8, u8),
    displacement: i32,
    flags: MemFlags,
    words: [T; 2],
}

impl ScalarStores<Words<4>> {
    pub fn observe(self, context: &mut Context) -> Result<ScalarStores<StoreObservations>, NativeCompileError> {
        let stores = self.stores.clone();
        let native_width = self.native_width;
        self.map(|words| {
            let [data, prefix, word, count] = words.after_compaction(&context.func)?;
            let count = context.observe_value(count);
            let native = if let Some(width) = native_width {
                let &[(_, store)] = stores.as_slice() else { return None };
                if verify_store_order(&context.func, &context.cfg, store, [data, prefix, word], &BTreeMap::new(), Some(width))
                    != Some((0, width))
                {
                    return None;
                }
                let (offset, args) = native_store(&context.func, store, width)?;
                Some((offset, observe_store(context, store, args)))
            } else {
                None
            };
            let byte_offset = native_width.filter(|&width| width > 1)
                .and_then(|_| IndexFormula::byte_offset(context, stores[0].1, prefix));
            let mut exact_bytes = BTreeMap::new();
            let words = stores.into_iter().map(|(_, store)| {
                context.observe_pruning(store);
                if native_width.is_none()
                    && let Some(footprint) = verify_store(&context.func, &context.cfg, store, [data, prefix, word], &BTreeMap::new())
                    && let Some((_, displacement, flags, words)) = store_operands(&context.func, store)
                {
                    let words = observe_store(context, store, words);
                    exact_bytes.insert(store, ByteStore { footprint, displacement, flags, words });
                }
                [data, prefix, word].map(|value| context.observe_scoped_value(store, value))
            }).collect();
            Some(StoreObservations { words, count, native, byte_offset, exact_bytes })
        })
    }
}

pub(in crate::native_artifact::program::compact) struct CapturedStores {
    site: u32,
    stores: Vec<(usize, ir::Inst, [ir::Value; 3])>,
    finish: ir::Block,
    range: Option<(ir::Block, ir::Inst)>,
    count: ir::Value,
    native_width: Option<u8>,
    private: bool,
    native: Option<(i32, [ir::Value; 2])>,
    exact_bytes: BTreeMap<ir::Inst, ByteStore<ir::Value>>,
}

impl CapturedStores {
    pub fn instructions(&self) -> impl Iterator<Item = ir::Inst> + '_ {
        self.stores.iter().map(|&(_, inst, _)| inst)
    }

    pub fn transfer(&self, context: &mut Context, map: &OutlineProjection<'_>) -> Option<ScalarStores<StoreObservations>> {
        let finish = (map.block)(self.finish)?;
        let range = match self.range {
            Some((block, guard)) if constant_count(context, (map.word)(self.count)?).is_none() => {
                Some(((map.block)(block)?, (map.instruction)(guard)?))
            }
            _ => None,
        };
        let count = context.observe_value((map.word)(self.count)?);
        let mut stores = Vec::with_capacity(self.stores.len());
        let mut words = Vec::with_capacity(self.stores.len());
        for &(ordinal, original, arguments) in &self.stores {
            let at = (map.instruction)(original)?;
            let [Some(data), Some(prefix), Some(word)] = arguments.map(map.word) else { return None };
            context.observe_pruning(at);
            stores.push((ordinal, at));
            words.push([data, prefix, word].map(|word| context.observe_scoped_value(at, word)));
        }
        let native = if let Some((offset, args)) = self.native {
            let &[(_, at)] = stores.as_slice() else { return None };
            let args = [(map.word)(args[0])?, (map.word)(args[1])?];
            Some((offset, observe_store(context, at, args)))
        } else {
            None
        };
        // The outlined body has its own SSA numbering and scope. Derive
        // its formula only from the mapped, current offset word.
        let byte_offset = self.native_width.filter(|&width| width > 1).and_then(|_| {
            let &[(_, at)] = stores.as_slice() else { return None };
            let bytes = context.observed_value(words.first()?[1])?;
            if !context.cfg.is_valid() {
                context.compute_cfg();
            }
            IndexFormula::byte_offset(context, at, bytes)
        });
        let exact_bytes = self.exact_bytes.iter().filter_map(|(&original, stamp)| {
            let at = (map.instruction)(original)?;
            let [Some(word), Some(address)] = stamp.words.map(map.word) else { return None };
            let words = observe_store(context, at, [word, address]);
            Some((at, ByteStore { footprint: stamp.footprint, displacement: stamp.displacement, flags: stamp.flags, words }))
        }).collect();
        Some(ScalarStores { site: self.site, stores, finish, range, native_width: self.native_width, private: self.private, words: StoreObservations { words, count, native, byte_offset, exact_bytes } })
    }
}

impl ScalarStores<StoreObservations> {
    pub fn instructions(&self) -> impl Iterator<Item = ir::Inst> + '_ {
        self.stores.iter().map(|&(_, inst)| inst)
    }

    pub fn capture_outline(&self, context: &Context) -> Option<CapturedStores> {
        let mut stores = Vec::new();
        for (&(ordinal, at), origins) in self.stores.iter().zip(&self.words.words) {
            if context.was_pruned_unreachable(at) {
                continue;
            }
            context.func.layout.inst_block(at)?;
            let [Some(data), Some(prefix), Some(word)] = origins.map(|index| context.observed_value(index)) else { return None };
            stores.push((ordinal, at, [data, prefix, word]));
        }
        let count = context.observed_value(self.words.count)?;
        let native = if let Some((offset, indices)) = self.words.native {
            Some((offset, [context.observed_value(indices[0])?, context.observed_value(indices[1])?]))
        } else {
            None
        };
        let exact_bytes = self.words.exact_bytes.iter().filter_map(|(&at, stamp)| {
            context.func.layout.inst_block(at)?;
            let [Some(word), Some(address)] = stamp.words.map(|index| context.observed_value(index)) else { return None };
            Some((at, ByteStore { footprint: stamp.footprint, displacement: stamp.displacement, flags: stamp.flags, words: [word, address] }))
        }).collect();
        Some(CapturedStores { site: self.site, stores, finish: self.finish, range: self.range, count, native_width: self.native_width, private: self.private, native, exact_bytes })
    }

    pub fn current_count(&self, context: &Context) -> Option<ir::Value> {
        self.range?;
        let word = context.observed_value(self.words.count)?;
        constant_count(context, word).is_none().then_some(word)
    }

    pub(super) fn bind(
        &self,
        context: &Context,
        bounds: &BTreeMap<ir::Value, u8>,
    ) -> Option<Vec<u32>> {
        if !context.domtree.is_reachable(self.finish) {
            if context.want_disasm {
                eprintln!("compact-stage: scalar store {} finish {} is unreachable, stores {:?}", self.site, self.finish, self.stores);
            }
            return self.instructions().all(|store| context.was_pruned_unreachable(store))
                .then(Vec::new);
        }
        if let Some(width) = self.native_width {
            let &[(lane, store)] = self.stores.as_slice() else { return None };
            let f = &context.func;
            let marker = if self.private {
                production_marks::private_replacement(self.site)?
            } else {
                production_marks::scalar_store(self.site, lane)?
            };
            let block = f.layout.inst_block(store)?;
            if f.srcloc(store) != marker || !context.domtree.dominates(block, self.finish, &f.layout) {
                return None;
            }
            let (offset, args) = native_store(f, store, width)?;
            let (expected_offset, observed) = self.words.native?;
            let same = |index, value| {
                context.observed_value(index).is_some_and(|expected| f.dfg.try_resolve_aliases(value) == Some(expected))
            };
            let same_value = same(observed[0], args[0]);
            if same_value && offset == expected_offset && same(observed[1], args[1]) {
                return Some(vec![marker.bits()]);
            }
            let &[observations] = self.words.words.as_slice() else { return None };
            let [Some(data), Some(bytes), Some(word)] = observations.map(|index| context.observed_value(index))
            else { return None };
            if same_value && offset.abs_diff(expected_offset) == u32::from(width)
                && super::production_reads::same_indexed_address(
                    context, data, bytes, self.words.byte_offset.as_ref(), args[1], offset,
                ).is_some()
            {
                return Some(vec![marker.bits()]);
            }
            let exact = verify_store_order(f, &context.cfg, store, [data, bytes, word], &BTreeMap::new(), Some(width));
            if exact != Some((0, width)) {
                eprintln!("compact-stage: indexed replacement {} (private {}) expected {data} + {bytes}, {word}, width {width}; selected {} with value match {same_value}",
                    self.site, self.private, f.dfg.display_inst(store));
                return None;
            }
            return Some(vec![marker.bits()]);
        }
        let count_word = context.observed_value(self.words.count)?;
        let fixed = constant_count(context, count_word);
        // A constant count can leave conditional stores in the selected CFG.
        // Replay the exact path when those blocks do not dominate the exit.
        let dominates_exit = |store| {
            context.was_pruned_unreachable(store)
                || context.func.layout.inst_block(store).is_some_and(|block| {
                    context.domtree.dominates(block, self.finish, &context.func.layout)
                })
        };
        if fixed.is_none() || self.range.is_some() && !self.instructions().all(dominates_exit) {
            let (begin, guard) = self.range?;
            let maximum = bounds.get(&count_word).copied();
            let result = paths::bind(self, context, begin, guard, count_word, maximum, fixed);
            if result.is_none() && context.want_disasm {
                let f = &context.func;
                eprintln!("compact-stage: scalar store {} with count {count_word} (maximum {maximum:?}), begin {begin}, finish {}, guard {guard} in {:?}", self.site,
                    self.finish, f.layout.inst_block(guard));
            }
            return result;
        };
        let count = fixed?;
        let mut written = 0_u16;
        let mut retained = Vec::new();
        for (&(lane, store), observations) in self.stores.iter().zip(&self.words.words) {
            if context.was_pruned_unreachable(store) {
                continue;
            }
            let marker = production_marks::scalar_store(self.site, lane)?;
            let block = context.func.layout.inst_block(store)?;
            if context.func.srcloc(store) != marker
                || (block != self.finish && !context.domtree.dominates(block, self.finish, &context.func.layout))
            {
                if context.want_disasm {
                    eprintln!("compact-stage: scalar store {} block {block} lacks finish dominance for {}", self.site, self.finish);
                }
                return None;
            }
            let current = observations.map(|index| context.observed_value(index));
            let [Some(data), Some(prefix), Some(word)] = current else {
                if context.want_disasm {
                    eprintln!("compact-stage: scalar store {} lost one of its current words {current:?}", self.site);
                }
                return None;
            };
            // Follow the exact value and address uses through rematerialization,
            // as on the variable-count paths. Otherwise re-derive the footprint.
            let Some((offset, width)) = self.words.exact_footprint(context, store).or_else(|| {
                verify_store(&context.func, &context.cfg, store, [data, prefix, word], &BTreeMap::new())
            }) else {
                if context.want_disasm {
                    let f = &context.func;
                    fn describe(f: &ir::Function, value: ir::Value, depth: u8) -> String {
                        if depth == 0 {
                            return value.to_string();
                        }
                        match f.dfg.value_def(f.dfg.resolve_aliases(value)) {
                            ValueDef::Result(inst, _) => {
                                let values = f.dfg.inst_args(inst).iter().map(|&arg| describe(f, arg, depth - 1)).collect::<Vec<_>>();
                                format!("{} from {values:?}", f.dfg.display_inst(inst))
                            }
                            _ => value.to_string(),
                        }
                    }
                    let describe = |value| describe(f, value, 3);
                    let actual = f.dfg.inst_args(store).iter().map(|&value| describe(value)).collect::<Vec<_>>();
                    eprintln!("compact-stage: scalar store {} {} uses {actual:?}, expected {:?}", self.site,
                        f.dfg.display_inst(store), [data, prefix, word].map(describe));
                }
                return None;
            };
            if offset.checked_add(width)? > count {
                return None;
            }
            written |= ((1_u16 << width) - 1) << offset;
            retained.push(marker.bits());
        }
        // Each retained write is unavoidable on the normal append exit.
        // Combining alternate writes cannot satisfy the prefix footprint.
        if context.want_disasm && written != (1_u16 << count) - 1 {
            eprintln!("compact-stage: scalar store {} selected footprint {written:#x}, expected {} bytes", self.site, count);
        }
        (written == (1_u16 << count) - 1).then_some(retained)
    }
}

fn verify_store(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    store: ir::Inst,
    [data, prefix, word]: [ir::Value; 3],
    inherited: &BTreeMap<ir::Value, Operand>,
) -> Option<(u8, u8)> {
    verify_store_order(f, cfg, store, [data, prefix, word], inherited, None)
}

fn store_operands(f: &ir::Function, store: ir::Inst) -> Option<(u8, i32, MemFlags, [ir::Value; 2])> {
    let InstructionData::Store { opcode, flags, offset, args } = f.dfg.insts[store] else { return None };
    let width = match opcode {
        Opcode::Store => f.dfg.ctrl_typevar(store).bytes(),
        Opcode::Istore8 => 1,
        Opcode::Istore16 => 2,
        Opcode::Istore32 => 4,
        _ => return None,
    };
    Some((u8::try_from(width).ok()?, offset.into(), flags, args))
}

fn native_store(f: &ir::Function, store: ir::Inst, width: u8) -> Option<(i32, [ir::Value; 2])> {
    let (actual, offset, flags, args) = store_operands(f, store)?;
    (actual == width && flags == MemFlags::new()).then_some((offset, args))
}

impl StoreObservations {
    fn exact_footprint(&self, context: &Context, at: ir::Inst) -> Option<(u8, u8)> {
        let expected = self.exact_bytes.get(&at)?;
        let f = &context.func;
        let (width, offset, flags, args) = store_operands(f, at)?;
        if (width, offset, flags) != (expected.footprint.1, expected.displacement, expected.flags) {
            return None;
        }
        let same = expected.words.into_iter().zip(args).all(|(index, value)| {
            context.observed_value(index).is_some_and(|known| f.dfg.try_resolve_aliases(value) == Some(known))
        });
        same.then_some(expected.footprint)
    }
}

fn observe_store(context: &mut Context, store: ir::Inst, [word, address]: [ir::Value; 2]) -> [usize; 2] {
    [context.observe_operand(store, 0, word), context.observe_operand(store, 1, address)]
}

fn verify_store_order(
    f: &ir::Function,
    cfg: &ControlFlowGraph, store: ir::Inst, [data, prefix, word]: [ir::Value; 3],
    inherited: &BTreeMap<ir::Value, Operand>, native_width: Option<u8>,
) -> Option<(u8, u8)> {
    let InstructionData::Store { opcode, args: [value, address], offset, flags } = f.dfg.insts[store]
    else { return None };
    let width = match opcode {
        Opcode::Store => f.dfg.ctrl_typevar(store).bytes(),
        Opcode::Istore8 => 1,
        Opcode::Istore16 => 2,
        Opcode::Istore32 => 4,
        _ => return None,
    };
    let native = MemFlags::new();
    let order_matches = match native_width {
        Some(expected) => u32::from(expected) == width && flags == native,
        None => flags == native.with_endianness(Endianness::Little) || width == 1 && flags == native,
    };
    if !matches!(width, 1 | 2 | 4 | 8) || !order_matches {
        return None;
    }
    let width = u8::try_from(width).ok()?;
    let mut roots = inherited.clone();
    let base = Operand::add(
        current_word(f, cfg, data, &mut roots)?,
        offset_word(f, cfg, prefix, &mut roots, 8)?,
    );
    let source = scalar_word(f, cfg, word, &mut roots, 8)?;
    roots.insert(f.dfg.try_resolve_aliases(word)?, source.clone());
    let selected = |value| Operand::selected_in(f, cfg, value, &roots);
    let (base, base_terms) = linear_address(base);
    let address = Operand::add(selected(address)?, Operand::Constant(i64::from(i32::from(offset))));
    let (address, address_terms) = linear_address(address);
    if address_terms != base_terms {
        return None;
    }
    let offset = u8::try_from(address.wrapping_sub(base)).ok().filter(|&offset| offset < 8)?;
    let mask = (u64::MAX >> (64 - width * 8)) as i64;
    let expected = extract_bits(source, i64::from(offset) * 8, mask);
    let same_value = store_value(f, cfg, value, &roots, 8)
        .is_some_and(|actual| extract_bits(actual, 0, mask) == expected)
        || bits::equal(f, &roots, value, word, offset * 8, width * 8);
    same_value.then_some((offset, width))
}

fn extract_bits(word: Operand, shift: i64, mask: i64) -> Operand {
    let complement = |v| Operand::difference(Operand::Constant(mask), v);
    match word {
        Operand::Difference(left, right) if *left == Operand::Constant(-1) => {
            complement(Operand::mask(Operand::shift_right(*right, shift), mask))
        }
        Operand::ShiftRight(word, earlier) => {
            let total = shift + i64::from(earlier);
            let final_mask = mask & (u64::MAX >> shift) as i64;
            if total < 64 {
                extract_bits(*word, total, final_mask & (u64::MAX >> total) as i64)
            } else {
                Operand::Constant(0)
            }
        }
        word => Operand::mask(Operand::shift_right(word, shift), mask),
    }
}

fn store_value(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    value: ir::Value,
    roots: &BTreeMap<ir::Value, Operand>,
    depth: u8,
) -> Option<Operand> {
    let value = f.dfg.try_resolve_aliases(value)?;
    if depth != 0 && let ValueDef::Result(inst, 0) = f.dfg.value_def(value) {
        match f.dfg.insts[inst] {
            InstructionData::UnaryImm { opcode: Opcode::Iconst, imm } => {
                return Some(Operand::Constant(imm.bits()));
            }
            InstructionData::Unary { opcode: Opcode::Ireduce, arg } => {
                return store_value(f, cfg, arg, roots, depth - 1);
            }
            InstructionData::Unary { opcode: Opcode::Bnot, arg } => {
                let word = store_value(f, cfg, arg, roots, depth - 1)?;
                return Some(Operand::difference(Operand::Constant(-1), word));
            }
            _ => (),
        }
    }
    Operand::selected_in(f, cfg, value, roots)
}

fn current_word(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    value: ir::Value,
    roots: &mut BTreeMap<ir::Value, Operand>,
) -> Option<Operand> {
    let value = f.dfg.try_resolve_aliases(value)?;
    if let Some(operand) = roots.get(&value) {
        return Some(operand.clone());
    }
    let operand = Operand::selected_in(f, cfg, value, &BTreeMap::new())
        .filter(|word| matches!(word, Operand::Constant(_)))
        .unwrap_or(Operand::CurrentWord(value));
    roots.insert(value, operand.clone());
    Some(operand)
}

fn offset_word(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    value: ir::Value,
    roots: &mut BTreeMap<ir::Value, Operand>,
    depth: u8,
) -> Option<Operand> {
    let value = f.dfg.try_resolve_aliases(value)?;
    if let Some(word) = roots.get(&value) {
        return Some(word.clone());
    }
    if depth != 0
        && f.dfg.value_type(value) == ir::types::I64
        && let ValueDef::Result(at, 0) = f.dfg.value_def(value)
    {
        let result = match f.dfg.insts[at] {
            InstructionData::Binary { opcode: Opcode::Iadd | Opcode::Isub, args } => {
                let [left, right] = args;
                let left = offset_word(f, cfg, left, roots, depth - 1)?;
                let right = offset_word(f, cfg, right, roots, depth - 1)?;
                Some(if f.dfg.insts[at].opcode() == Opcode::Iadd {
                    Operand::add(left, right)
                } else {
                    Operand::difference(left, right)
                })
            }
            InstructionData::BinaryImm64 { opcode: Opcode::IaddImm, arg, imm } => {
                Some(Operand::add(offset_word(f, cfg, arg, roots, depth - 1)?, Operand::Constant(imm.bits())))
            }
            _ => None,
        };
        if let Some(word) = result {
            roots.insert(value, word.clone());
            return Some(word);
        }
    }
    current_word(f, cfg, value, roots)
}

fn scalar_word(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    value: ir::Value,
    roots: &mut BTreeMap<ir::Value, Operand>,
    remaining: u8,
) -> Option<Operand> {
    let value = f.dfg.try_resolve_aliases(value)?;
    if remaining != 0
        && let ValueDef::Result(inst, 0) = f.dfg.value_def(value)
        && f.dfg.value_type(value) == ir::types::I64
    {
        if let InstructionData::Unary { opcode: Opcode::Bnot, arg } = f.dfg.insts[inst] {
            let word = scalar_word(f, cfg, arg, roots, remaining - 1)?;
            return Some(Operand::difference(Operand::Constant(-1), word));
        }
        let mask = match f.dfg.insts[inst] {
            InstructionData::BinaryImm64 { opcode: Opcode::BandImm, arg, imm } => {
                Some((arg, imm.bits()))
            }
            InstructionData::Binary { opcode: Opcode::Band, args: [left, right] } => {
                match (Operand::selected_in(f, cfg, left, &BTreeMap::new()), Operand::selected_in(f, cfg, right, &BTreeMap::new())) {
                    (Some(Operand::Constant(mask)), _) => Some((right, mask)),
                    (_, Some(Operand::Constant(mask))) => Some((left, mask)),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some((word, mask)) = mask {
            return Some(Operand::mask(scalar_word(f, cfg, word, roots, remaining - 1)?, mask));
        }
    }
    current_word(f, cfg, value, roots)
}

fn constant_count(context: &Context, count: ir::Value) -> Option<u8> {
    let f = &context.func;
    let count = exact_integer(f, count).or_else(|| match Operand::selected_in(f, &context.cfg, count, &BTreeMap::new())? {
        Operand::Constant(count) => Some(count as u64),
        _ => None,
    })?;
    u8::try_from(count).ok().filter(|&count| count <= 8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_artifact::program::compact::le_scalar_stores::{Packing, store};
    use cranelift_codegen::ir::{AbiParam, InstBuilder, condcodes::IntCC, types};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn narrowed_complement_retains_the_same_byte_and_exact_destination() {
        let mut f = ir::Function::new();
        f.signature.params.extend([AbiParam::new(types::I64); 4]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut f, &mut frontend);
        let at = b.create_block();
        b.switch_to_block(at);
        b.append_block_params_for_function_params(at);
        let [data, prefix, source, unrelated]: [_; 4] = b.block_params(at).try_into().unwrap();
        let word = b.ins().bnot(source);
        let low = b.ins().ireduce(types::I8, source);
        let low = b.ins().bnot(low);
        let address = b.ins().iadd(data, prefix);
        let write = b.ins().store(MemFlags::new(), low, address, 0);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let roots = BTreeMap::new();
        let cfg = ControlFlowGraph::with_function(&f);
        assert_eq!(verify_store(&f, &cfg, write, [data, prefix, word], &roots), Some((0, 1)));
        assert_eq!(verify_store(&f, &cfg, write, [unrelated, prefix, word], &roots), None);
        assert_eq!(verify_store(&f, &cfg, write, [data, prefix, source], &roots), None);
    }

    #[test]
    fn retained_low_bits_and_canceled_offsets_keep_the_same_store() {
        let mut f = ir::Function::new();
        f.signature.params.extend([AbiParam::new(types::I64); 5]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut f, &mut frontend);
        let at = b.create_block();
        b.switch_to_block(at);
        b.append_block_params_for_function_params(at);
        let [data, prefix, source, shift, unrelated]: [_; 5] = b.block_params(at).try_into().unwrap();
        let original = b.ins().ishl(source, shift);
        let low = b.ins().band_imm(source, 255);
        let selected = b.ins().ishl(low, shift);
        let selected = b.ins().ireduce(types::I8, selected);
        let after = b.ins().iadd_imm(prefix, 1);
        let before = b.ins().iadd_imm(after, -1);
        let address = b.ins().iadd(data, prefix);
        let write = b.ins().store(MemFlags::new(), selected, address, 0);
        let wrong = b.ins().ishl(source, unrelated);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let roots = BTreeMap::new();
        let cfg = ControlFlowGraph::with_function(&f);
        assert_eq!(verify_store(&f, &cfg, write, [data, before, original], &roots), Some((0, 1)));
        assert_eq!(verify_store(&f, &cfg, write, [data, before, wrong], &roots), None);
        assert_eq!(verify_store(&f, &cfg, write, [data, after, original], &roots), None);
    }

    #[test]
    fn adjacent_halfword_store_retains_its_exact_row_lane_and_value() {
        let mut context = Context::new();
        context.func.signature.params.extend([AbiParam::new(types::I64); 4]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [data, cursor, word, other]: [_; 4] = b.block_params(entry).try_into().unwrap();
        let index = b.ins().band_imm(cursor, 65535);
        let next = b.ins().iadd_imm(index, 2);
        let bytes = b.ins().imul_imm(next, 2);
        let address = b.ins().iadd(data, bytes);
        let one = b.ins().iconst(types::I64, 1);
        let prior = b.ins().iadd(index, next);
        let adjacent = b.ins().iadd(data, prior);
        let wrong_row = b.ins().iadd(other, prior);
        let source = b.ins().ireduce(types::I16, word);
        let wrong_word = b.ins().ireduce(types::I16, cursor);
        let first = b.func.dfg.num_insts();
        let at = b.ins().store(MemFlags::new(), source, address, 0);
        let end = b.func.dfg.num_insts();
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let stores = ScalarStores::capture_replacement(
            &mut context.func, 0, [data, bytes, word, one], first..end, entry, 2, true,
        ).unwrap().before_compaction(&context.func).unwrap();
        context.func.dfg.compact_values();
        context.flowgraph();
        let stores = stores.observe(&mut context).unwrap();
        // The original scale is dead once the store uses the previous
        // address. Its certified formula must survive that loss.
        let ValueDef::Result(scale, 0) = context.func.dfg.value_def(bytes) else { unreachable!() };
        context.func.dfg.replace(scale).iconst(types::I64, 0);
        assert!(stores.words.byte_offset.is_some());
        for (row, value, offset, valid) in [
            (adjacent, source, 2, true), (wrong_row, source, 2, false),
            (adjacent, source, 0, false), (adjacent, source, 4, false),
            (adjacent, wrong_word, 2, false),
        ] {
            context.func.dfg.replace(at).store(MemFlags::new(), value, row, offset);
            assert_eq!(stores.bind(&context, &BTreeMap::new()).is_some(), valid);
        }
    }

    #[test]
    fn fixed_store_witness_tracks_both_uses_after_selection() {
        use cranelift_codegen::settings::{Configurable, Flags};

        let mut context = Context::new();
        context.func.signature.params.extend([AbiParam::new(types::I64); 5]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [data, prefix, base, shift, extra]: [_; 5] = b.block_params(entry).try_into().unwrap();
        let shifted = b.ins().ishl(extra, shift);
        let word = b.ins().bor(base, shifted);
        let count = b.ins().iconst(types::I64, 1);
        let address = b.ins().iadd(data, prefix);
        let first = b.func.dfg.num_insts();
        let at = b.ins().istore8(MemFlags::new(), word, address, 0);
        let end = b.func.dfg.num_insts();
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let stores = ScalarStores::capture(
            &mut context.func, 0, [data, prefix, word, count], first..end, entry, None,
        ).unwrap().before_compaction(&context.func).unwrap();
        context.func.dfg.compact_values();
        context.flowgraph();
        let stores = stores.observe(&mut context).unwrap();
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
        assert_eq!(stores.words.exact_footprint(&context, at), Some((0, 1)));
        assert_eq!(stores.bind(&context, &BTreeMap::new()).unwrap().len(), 1);
        let other = context.func.dfg.block_params(entry)[4];
        for index in [0, 1] {
            let mut changed = context.clone_for_recompile();
            changed.func.dfg.inst_args_mut(at)[index] = other;
            changed.flowgraph();
            assert!(stores.words.exact_footprint(&changed, at).is_none());
            assert!(stores.bind(&changed, &BTreeMap::new()).is_none());
        }
    }

    #[test]
    fn constant_count_replays_retained_branches_and_rejects_excess_or_missing_bytes() {
        for (count, first, second, valid) in [
            (0, 0, 0, true), (1, 1, 0, true), (0, 1, 0, false),
            (1, 0, 0, false), (1, 1, 1, false), (2, 1, 0, false),
        ] {
            let mut context = Context::new();
            context.func.signature.params.extend([AbiParam::new(types::I64); 3]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            let begin = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let [data, prefix, word]: [_; 3] = b.block_params(entry).try_into().unwrap();
            let count_word = b.ins().iconst(types::I64, count);
            let guard = b.ins().jump(begin, &[]);
            b.switch_to_block(begin);
            let start = b.func.dfg.num_insts();
            let address = b.ins().iadd(data, prefix);
            for (lane, test) in [first, second].into_iter().enumerate() {
                let put = b.create_block();
                let next = b.create_block();
                let enabled = b.ins().iconst(types::I8, test);
                b.ins().brif(enabled, put, &[], next, &[]);
                b.switch_to_block(put);
                let part = b.ins().ushr_imm(word, (8 * lane) as i64);
                b.ins().istore8(MemFlags::new(), part, address, lane as i32);
                b.ins().jump(next, &[]);
                b.switch_to_block(next);
            }
            let finish = b.current_block().unwrap();
            let end = b.func.dfg.num_insts();
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let stores = ScalarStores::capture(
                &mut context.func, 0, [data, prefix, word, count_word], start..end,
                finish, Some((begin, guard)),
            ).unwrap().before_compaction(&context.func).unwrap();
            context.func.dfg.compact_values();
            context.flowgraph();
            let stores = stores.observe(&mut context).unwrap();
            let markers = stores.bind(&context, &BTreeMap::new());
            assert_eq!(markers.map(|ids| ids.len()), valid.then_some(2), "count {count}, tests {first}/{second}");
        }
    }

    #[test]
    fn variable_store_paths_require_the_current_count_and_every_byte() {
        for (mode, mutation) in [
            (Packing::Ends, 0), (Packing::Widths, 0), (Packing::Ends, 1), (Packing::Ends, 2), (Packing::Ends, 3),
        ] {
            let mut context = Context::new();
            context.func.signature.params.extend([AbiParam::new(types::I64); 5]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            let begin = b.create_block();
            let deny = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let [data, prefix, word, count, unrelated]: [_; 5] =
                b.block_params(entry).try_into().unwrap();
            let tested = if mutation == 1 { unrelated } else { count };
            let guard = if mutation == 3 {
                let excessive = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, tested, 8);
                b.ins().brif(excessive, deny, &[], begin, &[])
            } else {
                let valid = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, tested, 8);
                b.ins().brif(valid, begin, &[], deny, &[])
            };
            b.switch_to_block(deny);
            b.ins().return_(&[]);
            b.switch_to_block(begin);
            let first = b.func.dfg.num_insts();
            let address = b.ins().iadd(data, prefix);
            store(&mut b, address, word, count, mode);
            let finish = b.current_block().unwrap();
            let end = b.func.dfg.num_insts();
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let stores = ScalarStores::capture(
                &mut context.func, 0, [data, prefix, word, count], first..end,
                finish, Some((begin, guard)),
            ).unwrap();
            if mutation == 2 {
                let InstructionData::Store { offset, .. } = &mut context.func.dfg.insts[stores.stores[0].1]
                else { unreachable!() };
                *offset = 1.into();
            }
            let stores = stores.before_compaction(&context.func).unwrap();
            context.func.dfg.compact_values();
            context.flowgraph();
            let stores = stores.observe(&mut context).unwrap();
            assert_eq!(stores.bind(&context, &BTreeMap::new()).is_some(), matches!(mutation, 0 | 3), "mutation {mutation}");
        }
    }
}
