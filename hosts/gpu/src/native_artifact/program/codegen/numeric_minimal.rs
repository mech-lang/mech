//! Diagnostic native contract over the SAME checked numeric computation plan.
//! No ordinary entry selects this contract. Its compact typed boundary omits
//! exact resource/recovery state; source arithmetic and safe access remain.
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::codegen::control::plan::CodePlan;
use crate::native_artifact::compiler::{backend, offset};
use crate::native_artifact::program::prepare::{readonly_numeric::Proof, tail::Region};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;
use std::collections::{BTreeMap, BTreeSet};
#[path = "minimal_liveness.rs"]
mod liveness;
pub(in crate::native_artifact) const BOUNDS: u64 = 0x19301;
pub(in crate::native_artifact) const NEEDS_GROWTH: u64 = 0x19302;
pub(in crate::native_artifact) const UNSUPPORTED: u64 = 0x19303;

pub(in crate::native_artifact) fn input_words(
    proof: &Proof,
    carrier: u32,
) -> Result<Vec<usize>, NativeCompileError> {
    let mut out = proof
        .frame(carrier)
        .ok_or_else(|| backend("native input lacks carrier"))?
        .scalar_paths
        .iter()
        .map(|(_, word)| *word)
        .collect::<Vec<_>>();
    for (array, definition) in proof.arrays.iter().enumerate() {
        if matches!(
            definition.storage,
            super::super::prepare::readonly_numeric::ArrayStorage::PhaseLocal { .. }
        ) {
            continue;
        }
        out.extend(proof.view(array)..proof.view(array) + 4);
        out.extend(proof.capacity(array));
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}
pub(in crate::native_artifact) fn output_words(
    proof: &Proof,
    compact_packet: bool,
) -> Result<Vec<usize>, NativeCompileError> {
    let mut out = Vec::new();
    if let Some(array) = proof.result.direct_array() {
        if !compact_packet {
            out.extend(proof.view(array)..proof.view(array) + 4);
            out.extend(proof.capacity(array));
        }
    } else if let Some(frame) = proof.result.frame() {
        let recipe = proof
            .frames
            .iter()
            .find(|f| f.value == frame)
            .ok_or_else(|| backend("native result lost frame"))?;
        let mut scalars = recipe.scalar_paths.iter();
        for array in &recipe.arrays {
            if let Some(array) = array {
                if !compact_packet {
                    out.extend(proof.view(*array)..proof.view(*array) + 4);
                    out.extend(proof.capacity(*array));
                }
            } else {
                let (_, word) = scalars
                    .next()
                    .ok_or_else(|| backend("native result lost scalar path"))?;
                out.push(*word);
            }
        }
        if scalars.next().is_some() {
            return Err(backend("native result has unbound scalar paths"));
        }
    } else {
        return Err(backend(
            "diagnostic native result requires current frame/array recipe",
        ));
    }
    Ok(out)
}
fn constants(code: CodePlan<'_>) -> Result<BTreeMap<usize, u64>, NativeCompileError> {
    let mut result = BTreeMap::new();
    for index in 0..code.constant_count() {
        let (value, word) = code.constant(index)?;
        if let Some(word) = word {
            result.insert(value.get() as usize, word);
        }
    }
    if let CodePlan::Program(p) = code {
        for (target, values) in p.metadata().scalar_aggregates.constants() {
            let (base, count) = p
                .metadata()
                .scalar_aggregates
                .slot(*target)
                .ok_or_else(|| backend("native aggregate constant lacks words"))?;
            if count != values.len() {
                return Err(backend("native aggregate constant width differs"));
            }
            for (index, &word) in values.iter().enumerate() {
                result.insert(base + index, word);
            }
        }
    }
    Ok(result)
}
/// Supplement the canonical phase bank with the immutable scalar values
/// that the exact complete tagged body reads directly from its ancestor.
pub(in crate::native_artifact) fn compact_scalar_captures(
    code: CodePlan<'_>,
    region: &Region,
    private: Option<&crate::native_artifact::program::compact::PrivatePhase>,
) -> Result<Vec<usize>, NativeCompileError> {
    let (Some(proof), CodePlan::Program(prepared)) = (&region.numeric, code) else {
        return Ok(Vec::new());
    };
    if proof
        .tagged
        .as_ref()
        .is_none_or(|variant| variant.prefix.is_none())
    {
        return Ok(Vec::new());
    }
    let shadow = region
        .shadow
        .ok_or_else(|| backend("numeric phase lacks its private bank"))?;
    let constants = constants(code)?;
    let shadow_entry = private.is_some_and(|phase| phase.shadow.is_some());
    let known = input_words(proof, region.tail.carrier().get())?
        .into_iter()
        .map(|word| shadow + word)
        .chain(constants.keys().copied())
        .chain(initial_bank_words(proof, shadow, shadow_entry))
        .collect();
    let result = if shadow_entry {
        Vec::new()
    } else {
        output_words(proof, false)?
    };
    let required = liveness::required(
        code,
        proof,
        shadow,
        region.tail.header() as usize,
        region.tail.exit() as usize,
        &result,
        &private.map(|p| p.exports(shadow)).unwrap_or_default(),
    )?;
    let plan = prepared.plan();
    let mut captures = Vec::new();
    for &word in required.difference(&known) {
        if plan
            .values()
            .get(word)
            .and_then(|value| value.scalar_kind())
            .is_none()
        {
            return Err(backend(
                "compact phase requires an unsupported capture lane",
            ));
        }
        crate::native_artifact::program::prepare::captured_numeric::immutable_source_id(
            plan,
            &region.tail,
            word as u32,
        )
        .map_err(backend)?;
        captures.push(word);
    }
    Ok(captures)
}

fn initial_bank_words(
    proof: &Proof,
    shadow: usize,
    shadow_entry: bool,
) -> impl Iterator<Item = usize> + '_ {
    proof
        .map_banks
        .iter()
        .filter(move |_| shadow_entry)
        .flat_map(move |bank| {
            let view = shadow + proof.view(bank.array);
            (view..view + 4)
                .chain(proof.map_bank(bank.array).map(|word| shadow + word))
                .chain([shadow + proof.private_flag(bank.array)])
        })
}

pub(in crate::native_artifact) struct Boundary<'a> {
    shadow_entry: bool,
    pub(super) storage: Option<&'a crate::native_artifact::program::compact::arrays::Arrays>,
    owners: Vec<Option<cranelift_frontend::Variable>>,
    fixed_capacities: Vec<Option<Value>>,
    no_growth: Option<&'a crate::native_artifact::program::compact::NoGrowth>,
    error_origin_base: usize,
    pub input: Value,
    pub output: Value,
    pub entry: Vec<usize>,
    input_constants: BTreeMap<usize, u64>,
    captures: Vec<usize>,
    pub result: Vec<usize>,
    pub shadow: usize,
    pub exit: usize,
    handoffs: BTreeMap<usize, Vec<(usize, usize)>>,
    selected_output: Option<&'a BTreeSet<usize>>,
}
impl<'a> Boundary<'a> {
    pub fn new(
        b: &mut FunctionBuilder<'_>,
        input: Value,
        output: Value,
        code: CodePlan<'_>,
        region: &Region,
        storage: Option<&'a crate::native_artifact::program::compact::arrays::Arrays>,
        private: Option<&crate::native_artifact::program::compact::PrivatePhase>,
        no_growth: Option<&'a crate::native_artifact::program::compact::NoGrowth>,
    ) -> Result<Self, NativeCompileError> {
        let proof = region
            .numeric
            .as_ref()
            .ok_or_else(|| backend("native computation requires numeric proof"))?;
        // A concrete compact caller can also enter a complete single-loop
        // proof. Standalone diagnostics retain their existing nested contract.
        let private = private.filter(|contract| storage.is_some() && contract.permits(proof));
        if private.is_none()
            && (!proof.exits.is_empty()
                || proof
                    .phase
                    .as_ref()
                    .map_or(storage.is_none(), |p| p.checked_children))
        {
            return Err(backend(
                "diagnostic native computation requires a complete synchronous phase",
            ));
        }
        let mut entry = input_words(proof, region.tail.carrier().get())?;
        let input_constants =
            private.map_or_else(BTreeMap::new, |phase| phase.packet_constants(proof));
        entry.retain(|word| !input_constants.contains_key(word));
        let captures = if storage.is_some() {
            compact_scalar_captures(code, region, private)?
        } else {
            Vec::new()
        };
        let owner_offset = entry.len() + captures.len();
        // This transport is selected only for the same checked private
        // fixed-view phase. Its caller keeps every owner and capacity.
        let compact_packet = private.is_some_and(|contract| contract.compact_packet());
        let mut ordinal = 0;
        let owners = if storage.is_some() && !compact_packet {
            proof
                .arrays
                .iter()
                .map(|array| {
                    if !array.writable {
                        return Ok(None);
                    }
                    let owner = b.declare_var(types::I64);
                    let value = b.ins().load(
                        types::I64,
                        MemFlags::new(),
                        input,
                        offset(owner_offset + ordinal)?,
                    );
                    ordinal += 1;
                    b.def_var(owner, value);
                    Ok(Some(owner))
                })
                .collect::<Result<Vec<_>, NativeCompileError>>()?
        } else {
            Vec::new()
        };
        // Fixed indexed updates cannot change backing capacity. Preserve its
        // actual typed entry value without inventing append coordinates.
        let mut fixed = 0;
        let fixed_capacities = proof
            .arrays
            .iter()
            .enumerate()
            .map(|(array, definition)| {
                if storage.is_none()
                    || compact_packet
                    || !definition.writable
                    || proof.capacity(array).is_some()
                {
                    return Ok(None);
                }
                let value = b.ins().load(
                    types::I64,
                    MemFlags::new(),
                    input,
                    offset(owner_offset + ordinal + fixed)?,
                );
                fixed += 1;
                Ok(Some(value))
            })
            .collect::<Result<Vec<_>, NativeCompileError>>()?;
        let shadow_entry = private.is_some_and(|phase| phase.shadow.is_some());
        Ok(Self {
            shadow_entry,
            storage,
            owners,
            fixed_capacities,
            no_growth,
            error_origin_base: 0,
            input,
            output,
            entry,
            input_constants,
            captures,
            result: if shadow_entry {
                Vec::new()
            } else {
                output_words(proof, compact_packet)?
            },
            shadow: region
                .shadow
                .ok_or_else(|| backend("native plan lacks logical field coordinates"))?,
            exit: region.tail.exit() as usize,
            handoffs: private
                .map(|contract| contract.exports(region.shadow.unwrap()))
                .unwrap_or_default(),
            selected_output: None,
        })
    }
    pub fn with_selected_output(mut self, words: Option<&'a BTreeSet<usize>>) -> Self {
        self.selected_output = words;
        self
    }
    pub fn with_error_origin_base(mut self, base: usize) -> Self {
        assert!(self.handoffs.is_empty());
        self.error_origin_base = base;
        self
    }

    pub(super) fn capture_count(&self) -> usize {
        self.captures.len()
    }

    pub fn words(
        &self,
        b: &mut FunctionBuilder<'_>,
        code: CodePlan<'_>,
        proof: &Proof,
        header: usize,
        slots: BTreeSet<usize>,
        f64_slots: &BTreeSet<usize>,
    ) -> Result<Words, NativeCompileError> {
        let mut constants = constants(code)?;
        constants.extend(
            self.input_constants
                .iter()
                .map(|(&word, &value)| (self.shadow + word, value)),
        );
        let inputs = self
            .entry
            .iter()
            .map(|&word| self.shadow + word)
            .collect::<BTreeSet<_>>();
        let known = constants
            .keys()
            .copied()
            .chain(inputs.iter().copied())
            .chain(self.captures.iter().copied())
            .chain(initial_bank_words(proof, self.shadow, self.shadow_entry))
            .collect();
        let required = liveness::required(
            code,
            proof,
            self.shadow,
            header,
            self.exit,
            &self.result,
            &self.handoffs,
        )?;
        let missing = required.difference(&known).copied().collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(backend(format!(
                "native entry has unknown initial scalar words: {missing:?}"
            )));
        }
        let zero = b.ins().iconst(types::I64, 0);
        Words::new_with_f64_homes(b, zero, code, slots, f64_slots, |b, slot| {
            let value = if let Some(at) = slot
                .checked_sub(self.shadow)
                .and_then(|word| self.entry.iter().position(|&v| v == word))
            {
                b.ins()
                    .load(types::I64, MemFlags::new(), self.input, offset(at)?)
            } else if let Some(at) = self.captures.iter().position(|&word| word == slot) {
                b.ins().load(
                    types::I64,
                    MemFlags::new(),
                    self.input,
                    offset(self.entry.len() + at)?,
                )
            } else if let Some(&value) = constants.get(&slot) {
                b.ins().iconst(types::I64, value as i64)
            } else if proof.writes()
                && (0..proof.arrays.len()).any(|a| self.shadow + proof.private_flag(a) == slot)
            {
                b.ins().iconst(types::I64, 1)
            } else {
                zero
            };
            Ok(Some(value))
        })
    }
    pub fn handoff(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        site: usize,
    ) -> Result<Option<usize>, NativeCompileError> {
        let Some(exports) = self.handoffs.get(&site) else {
            return Ok(None);
        };
        for &(at, source) in exports {
            let value = words.read(b, source);
            b.ins()
                .store(MemFlags::new(), value, self.output, offset(at)?);
        }
        let status = b.ins().iconst(
            types::I64,
            crate::native_artifact::program::compact::PRIVATE_HANDOFF as i64,
        );
        let at = b.ins().iconst(types::I64, site as i64);
        b.ins().return_(&[status, at]);
        Ok(Some(exports.len()))
    }
    pub fn reject(&self, b: &mut FunctionBuilder<'_>, status: u64, error: Block) {
        let status = b.ins().iconst(types::I64, status as i64);
        b.ins().jump(error, &[status.into()]);
    }
    pub fn capacity(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        proof: &Proof,
        array: usize,
        maximum: usize,
        error: Block,
        cold_boundaries: &mut BTreeSet<Block>,
    ) -> Result<(), NativeCompileError> {
        if self
            .no_growth
            .is_some_and(|contract| contract.proves_append(array, maximum))
        {
            return Ok(());
        }
        let length = words.read(b, self.shadow + proof.view(array) + 1);
        let capacity = words.read(
            b,
            self.shadow
                + proof
                    .capacity(array)
                    .ok_or_else(|| backend("native append lacks capacity"))?,
        );
        let valid = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
        let available = b.ins().isub(capacity, length);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, available, maximum as i64);
        let enough = b.ins().band(valid, fits);
        let good = b.create_block();
        let bad = b.create_block();
        b.set_cold_block(bad);
        b.ins().brif(enough, good, &[], bad, &[]);
        b.switch_to_block(bad);
        if let Some(storage) = self.storage {
            // Real growth is a cold concrete-allocation boundary. The ordinary
            // funded successful path retains its existing no-general-call check.
            b.set_cold_block(bad);
            cold_boundaries.insert(bad);
            if maximum != 1 {
                return Err(backend(
                    "compact numeric adapter requires unit append growth",
                ));
            }
            let at = self.shadow + proof.view(array);
            let owner = b.use_var(self.owners[array].expect("writable compact owner"));
            let view = [
                words.read(b, at),
                length,
                capacity,
                words.read(b, at + 2),
                words.read(b, at + 3),
                owner,
            ];
            let result = storage.grow_numeric(b, &view, proof.arrays[array].width, error)?;
            for (source, destination) in [(0, at), (1, at + 1), (3, at + 2), (4, at + 3)] {
                words.write(b, destination, result[source]);
            }
            words.write(b, self.shadow + proof.capacity(array).unwrap(), result[2]);
            b.def_var(
                self.owners[array].expect("writable compact owner"),
                result[5],
            );
            b.ins().jump(good, &[]);
        } else {
            self.reject(b, NEEDS_GROWTH, error);
        }
        b.switch_to_block(good);
        Ok(())
    }
    pub fn origin(
        &self,
        b: &mut FunctionBuilder<'_>,
        site: usize,
    ) -> Result<(), NativeCompileError> {
        let site = self.failure_origin(b, site);
        self.store_failure_origin(b, site);
        Ok(())
    }
    pub fn failure_origin(&self, b: &mut FunctionBuilder<'_>, site: usize) -> Value {
        let relative = (site as i64).wrapping_sub(self.error_origin_base as i64);
        b.ins().iconst(types::I64, relative)
    }
    pub fn store_failure_origin(&self, b: &mut FunctionBuilder<'_>, origin: Value) {
        b.ins().store(MemFlags::new(), origin, self.output, 0);
    }
    pub fn finish(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        proof: &Proof,
    ) -> Result<(), NativeCompileError> {
        for (at, &word) in self.result.iter().enumerate() {
            if self
                .selected_output
                .is_some_and(|words| !words.contains(&(1 + at)))
            {
                continue;
            }
            let value = words.read(b, self.shadow + word);
            b.ins()
                .store(MemFlags::new(), value, self.output, offset(1 + at)?);
        }
        if !self.owners.is_empty() {
            let mut ordinal = 0;
            for (array, &owner) in self.owners.iter().enumerate() {
                let Some(owner) = owner else {
                    continue;
                };
                let first = 1 + self.result.len() + ordinal * 6;
                ordinal += 1;
                if self
                    .selected_output
                    .is_some_and(|words| words.range(first..first + 6).next().is_none())
                {
                    continue;
                }
                let view = self.shadow + proof.view(array);
                let capacity = if let Some(capacity) = proof.capacity(array) {
                    words.read(b, self.shadow + capacity)
                } else {
                    self.fixed_capacities[array]
                        .ok_or_else(|| backend("compact fixed result lacks actual capacity"))?
                };
                let current = [
                    words.read(b, view),
                    words.read(b, view + 1),
                    capacity,
                    words.read(b, view + 2),
                    words.read(b, view + 3),
                    b.use_var(owner),
                ];
                for (lane, value) in current.into_iter().enumerate() {
                    if self
                        .selected_output
                        .is_some_and(|words| !words.contains(&(first + lane)))
                    {
                        continue;
                    }
                    b.ins()
                        .store(MemFlags::new(), value, self.output, offset(first + lane)?);
                }
            }
        }
        Ok(())
    }
}
