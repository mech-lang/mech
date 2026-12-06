//! Lower canonical control directly to CLIF. Numeric locals are SSA words.
//! Repeated collection builders reuse one compiler-selected buffer each.
use super::super::{Arg, Helper};
use super::{Body, Result, Step};
use crate::native_artifact::abi::{STATUS_ARITHMETIC, STATUS_INTEGRITY};
use crate::native_artifact::compiler::{backend, primitive};
use crate::native_artifact::control_compiler::literal_equal;
use crate::native_artifact::program::prepare::collection_reductions::{generator, string_word_lookup};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use cranelift_frontend::Variable;
use cranelift_module::{FuncId, Module};
use cranelift_object::ObjectModule;
use mech_core::{
    CardinalitySpec, DimensionExpr as D, FloatWidth, IntegerWidth, Schema, SchemaBody as S, ValueData,
};
use mech_engine::resident::collection_reductions::{CountKeyKind, unrestricted_row};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as P, NativeCollectionResult, NativeCollectionSource as Source,
    NativeControlLoop as Loop, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeIterationValueScope as Scope, NativeMatchAction as Scalar, NativeMatchTerminator as End,
    NativeMatchValue as Id, NativeProgramArtifactPlan as Plan, NativeProgramLibraryTemplate,
    NativeProgramProducerRole as Producer, NativeProgramReadRole as Read,
    NativeScalarKind, NativeStructuralObservation, NativeStructuralStep,
};
use std::collections::BTreeSet;

#[path = "flow_carriers.rs"]
mod carriers;
#[path = "flow_library.rs"]
mod library;
#[path = "private_rows.rs"]
mod private_rows;
#[path = "flow_pair_index.rs"]
mod pair_index;
#[path = "flow_pair_text.rs"]
mod pair_text;
#[path = "flow_lifetime.rs"]
mod lifetime;
#[path = "flow_residue.rs"]
mod residue;
#[path = "flow_shapes.rs"]
mod shapes;
#[path = "flow_strings.rs"]
mod strings;
#[path = "flow_split_words.rs"]
mod split_words;
#[path = "flow_seen_sets.rs"]
mod seen_sets;
#[path = "flow_wide.rs"]
mod wide;

const U64: S = S::UnsignedInteger(IntegerWidth::W64);
const I64: S = S::SignedInteger(IntegerWidth::W64);
const U128: S = S::UnsignedInteger(IntegerWidth::W128);

fn words(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if matches!(element.as_ref(), S::UnsignedInteger(IntegerWidth::W64) | S::FloatingPoint(FloatWidth::W64) | S::Index)
            && dimensions.len() == 2
            && dimensions.iter().any(|axis| *axis == D::Constant(1)))
}

fn aggregate_buffer(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if matches!(element.as_ref(), S::Tuple(_) | S::Enum { .. } | S::Option(_))
            && dimensions.len() == 2
            && dimensions.iter().any(|axis| *axis == D::Constant(1)))
}

fn buffered(body: &S) -> bool {
    words(body) || aggregate_buffer(body) || wide::is_word_row(body, &U128)
}

fn word_set(body: &S) -> bool {
    matches!(body, S::Set { element, .. } if element.as_ref() == &U64)
}

fn word_set_cardinality(schema: &Schema) -> Result<Option<u64>> {
    let S::Set { cardinality, .. } = schema.body() else {
        return Err(backend("thin set requires a Set schema"));
    };
    match (cardinality, schema.dimension_parameters()) {
        (CardinalitySpec::Exact(D::Constant(count)), []) => Ok(Some(*count)),
        (CardinalitySpec::Exact(D::Parameter(id)), [parameter])
            if id.get() == 0
                && parameter.lifetime() == mech_core::DimensionLifetime::Turn
                && parameter.lower_bound() == &D::Constant(0)
                && parameter.upper_bound().is_none() => Ok(None),
        (CardinalitySpec::Dynamic { upper_bound: None }, []) => Ok(None),
        _ => Err(backend("unsupported thin set cardinality")),
    }
}

fn flat_buffer(body: &S) -> bool {
    buffered(body) || shapes::open_words(body) || word_set(body)
}

fn lines(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if element.as_ref() == &S::String && dimensions.len() == 2
            && dimensions[0] == D::Constant(1))
}

fn width(body: &S) -> Result<usize> {
    Ok(match body {
        S::String => 3,
        body if lines(body) => 3,
        &U128 => 2,
        S::Option(item) => width(item)?.checked_add(1)
            .ok_or_else(|| backend("thin optional width overflows"))?,
        S::Tuple(items) => items.iter().try_fold(0_usize, |sum, item| {
            sum.checked_add(width(item)?)
                .ok_or_else(|| backend("thin tuple width overflows"))
        })?,
        S::Enum { variants, .. } => {
            let mut payload_width = 0;
            for payload in variants.iter().filter_map(|variant| variant.payload.as_ref()) {
                payload_width = payload_width.max(width(payload)?);
            }
            payload_width.checked_add(1).ok_or_else(|| backend("thin enum width overflows"))?
        }
        S::Map { key, value, .. } if key.as_ref() == &S::String && value.as_ref() == &U64 => 1,
        other
            if flat_buffer(other)
                || *other == S::Index
                || NativeScalarKind::from_schema_body(other).is_some() =>
        {
            1
        }
        other => return Err(backend(format!("unsupported thin control value {other:?}"))),
    })
}

#[derive(Clone, Copy)]
struct Iteration {
    cursor: Variable,
    limit: Variable,
    first: Variable,
    next: Variable,
    owner: Variable,
}

struct Flow<'a, 'm, 'f> {
    body: &'a mut Body<'m, 'f, ObjectModule>,
    plan: &'a Plan,
    variables: Vec<Vec<Variable>>,
    buffers: Vec<Option<Value>>,
    carriers: Vec<Option<carriers::Storage>>,
    private_rows: private_rows::Rows,
    pair_indices: pair_index::Indices,
    prebuilt_indexes: Vec<bool>,
    frontier_expansions: Vec<Option<pair_index::Expansion>>,
    pair_count_filters: Vec<Option<pair_index::CountFilter>>,
    pair_text: pair_text::Batches,
    seen_sets: seen_sets::Edits,
    invariant_lanes: Vec<Vec<usize>>,
    stable_word_views: Vec<Option<(Variable, Variable)>>,
    singleton_cells: Vec<Option<Id>>,
    lengths: Vec<bool>,
    ascii_projections: Vec<Option<Id>>,
    ascii_byte_rows: Vec<bool>,
    decimal_effect_words: Vec<Option<Id>>,
    uniform_words: Vec<Option<Id>>,
    string_ranges: Vec<Option<strings::Endpoints>>,
    split_words: split_words::Splits,
    text_buffers: Vec<Option<Value>>,
    iterations: Vec<Iteration>,
    blocks: Vec<Block>,
    arithmetic_error: Block,
    completed: Block,
    integrity_error: Block,
    scratch: Value,
    period_scratch: Option<StackSlot>,
}

pub(super) fn emit(
    body: &mut Body<'_, '_, ObjectModule>,
    plan: &Plan,
    input: Id,
    max_stack_bytes: u64,
    recursive_entries: &[Option<FuncId>],
) -> Result<()> {
    let string_ranges = strings::selector_ranges(plan);
    // Constant folding can leave literal inputs without runtime readers.
    // Keep them in the validated plan without allocating physical lanes.
    let facts = plan.facts();
    let unused_constants: BTreeSet<_> = plan
        .constants()
        .iter()
        .map(|constant| constant.value())
        .filter(|value| facts.read_roles(*value).is_ok_and(|roles| roles.is_empty()))
        .map(|value| value.get() as usize)
        .collect();
    let variables = plan
        .values()
        .iter()
        .zip(&string_ranges)
        .enumerate()
        .map(|(index, (port, range))| {
            if unused_constants.contains(&index) {
                return Ok(Vec::new());
            }
            shapes::validate_schema(port.definition())?;
            let lanes = if range.is_some() { 2 } else { width(port.definition().body())? };
            Ok((0..lanes).map(|_| body.b.declare_var(types::I64)).collect())
        })
        .collect::<Result<Vec<_>>>()?;
    let iterations = plan
        .iterations()
        .iter()
        .map(|_| Iteration {
            cursor: body.b.declare_var(types::I64),
            limit: body.b.declare_var(types::I64),
            first: body.b.declare_var(types::I64),
            next: body.b.declare_var(types::I64),
            owner: body.b.declare_var(types::I64),
        })
        .collect();
    let blocks = plan
        .blocks()
        .iter()
        .map(|_| body.b.create_block())
        .collect();
    let scratch_lanes = plan.blocks().iter().filter_map(|block| match block.action() {
        Action::CollectionPush { value, .. } => Some(*value),
        _ => None,
    }).try_fold(3, |lanes, value| {
        width(plan.values()[value.get() as usize].definition().body())
            .map(|width| lanes.max(width))
    })?;
    let scratch_bytes = scratch_lanes.checked_mul(size_of::<u64>())
        .and_then(|bytes| u32::try_from(bytes).ok())
        .ok_or_else(|| backend("thin scratch size exceeds a stack slot"))?;
    let scratch = body.b.create_sized_stack_slot(
        StackSlotData::new(StackSlotKind::ExplicitSlot, scratch_bytes, 3),
    );
    let scratch = body.b.ins().stack_addr(types::I64, scratch, 0);
    let arithmetic_error = body.b.create_block();
    body.b.append_block_param(arithmetic_error, types::I64);
    let completed = body.b.create_block();
    let integrity_error = body.b.create_block();
    let private_rows = private_rows::Rows::derive(plan, &mut body.b);
    let mut uniform_words = vec![None; plan.iterations().len()];
    for uniform in facts.uniform_unsigned_collections() {
        if uniform.kind() == NativeScalarKind::U64 && !uniform.filtered() {
            uniform_words[uniform.iteration() as usize] = Some(uniform.word());
        }
    }
    let stable_word_views = stable_word_views(plan, &mut body.b);
    let ascii_projections = map_projections(plan);
    let ascii_byte_rows = ascii_byte_rows(plan, &ascii_projections, &stable_word_views);
    let pair_indices = pair_index::Indices::derive(plan, &mut body.b);
    let split_words = split_words::Splits::derive(plan);
    let pair_text = pair_text::derive(plan, &split_words);
    let seen_sets = seen_sets::Edits::derive(plan);
    let frontier_expansions = pair_index::expansions(plan, &pair_indices, &seen_sets);
    let pair_count_filters = pair_index::count_filters(plan, &pair_indices, &seen_sets);
    let prebuilt_indexes = pair_index::prebuilt_indexes(plan, &pair_indices, &pair_text);
    let mut flow = Flow {
        body,
        plan,
        variables,
        buffers: vec![None; plan.values().len()],
        carriers: vec![None; plan.iterations().len()],
        private_rows,
        pair_indices,
        prebuilt_indexes,
        pair_text,
        seen_sets,
        frontier_expansions,
        pair_count_filters,
        invariant_lanes: carriers::invariant_lanes(plan),
        stable_word_views,
        singleton_cells: library::singleton_cells(plan),
        lengths: vec![false; plan.values().len()],
        ascii_projections,
        ascii_byte_rows,
        decimal_effect_words: decimal_effect_words(plan),
        uniform_words,
        string_ranges,
        split_words,
        text_buffers: vec![None; plan.values().len()],
        iterations,
        blocks,
        arithmetic_error,
        completed,
        integrity_error,
        scratch,
        period_scratch: None,
    };
    flow.prepare(&unused_constants)?;
    flow.reserve_pair_indices()?;
    flow.reserve_memberships()?;
    let owned_carriers = lifetime::carrier_storage(
        plan,
        flow.buffers
            .iter()
            .enumerate()
            .filter_map(|(index, buffer)| buffer.is_some().then_some(index)),
        lifetime::BufferKind::Words,
    )?;
    let owned_text = lifetime::carrier_storage(
        plan,
        flow.text_buffers
            .iter()
            .enumerate()
            .filter_map(|(index, buffer)| buffer.is_some().then_some(index)),
        lifetime::BufferKind::Text,
    )?;
    flow.reserve_owned_carriers(owned_carriers, owned_text)?;
    let residue_queries = residue::queries(plan, max_stack_bytes);
    let joined_rows = residue::paired_text_periods(plan, &residue_queries).map(|(lines, join)| {
        let cursor = flow.body.b.declare_var(types::I64);
        let length = flow.body.b.declare_var(types::I64);
        let zero = flow.iconst(0);
        flow.body.b.def_var(cursor, zero);
        flow.body.b.def_var(length, zero);
        (lines, join, residue::JoinedPrefix { cursor, length })
    });
    flow.body
        .b
        .ins()
        .jump(flow.blocks[plan.entry() as usize], &[]);
    for (site, block) in plan.blocks().iter().enumerate() {
        flow.body.b.switch_to_block(flow.blocks[site]);
        if let Some(query) = &residue_queries[site] {
            let prefix = joined_rows
                .filter(|&(lines, join, _)| site == lines || site == join)
                .map(|(_, _, prefix)| prefix);
            flow.residue_query(query, prefix)?;
        }
        if site as u32 == plan.activation_boundary().unwrap_or(plan.entry()) {
            let handle = flow.body.handle(Helper::Stdin, &[])?;
            let text = flow.full_text(handle)?;
            flow.write(input, &text)?;
        }
        flow.action(block.action(), block.iteration(), recursive_entries.get(site).copied().flatten())
            .map_err(|err| backend(format!("thin control action {site}: {err:?}")))?;
        flow.terminate(block.terminator())?;
    }
    flow.body.b.switch_to_block(arithmetic_error);
    flow.body.b.ins().jump(flow.body.overflow, &[]);
    flow.body.b.switch_to_block(integrity_error);
    let status = flow.body.b.ins().iconst(types::I32, 3);
    flow.body.b.ins().return_(&[status]);
    flow.body.b.switch_to_block(completed);
    for output in plan.effects() {
        let status = if let Some(word) = flow.decimal_effect_words[output.value().get() as usize] {
            let word = flow.word(word)?;
            flow.body.raw(Helper::StdoutWord, &[word])?
        } else {
            let text = flow.get(output.value());
            flow.body.output_lines += 1;
            flow.call("mech_thin_flow_stdout", &text)?
        };
        flow.check_status(status);
    }
    Ok(())
}

/// Borrow an immutable, one-shot row after its builder completes. Restrict
/// readers to scalar access and length so the row cannot escape or be reused
/// as an update destination. Local builders can run again and keep the
/// ordinary handle-based access path.
fn stable_word_views(
    plan: &Plan,
    builder: &mut cranelift_frontend::FunctionBuilder<'_>,
) -> Vec<Option<(Variable, Variable)>> {
    let facts = plan.facts();
    let mut views = vec![None; plan.values().len()];
    for collection in plan.collections() {
        let row = collection.output();
        let index = row.get() as usize;
        if !words(plan.values()[index].definition().body()) {
            continue;
        }
        let Ok(definitions) = facts.definition_sites(row.get()) else { continue };
        let mut published = definitions.iter().filter(|site| site.role() != Producer::CollectionBuilder);
        let Some(definition) = published.next() else { continue };
        if definition.role() != Producer::MaterializedCollection
            || definition.iteration().is_some()
            || published.next().is_some()
        {
            continue;
        }
        let Ok(reads) = facts.read_roles(row) else { continue };
        let mut reads_cell = false;
        let borrowed = reads.iter().all(|read| {
            let Read::Action(site) = *read else { return false };
            let Action::LibraryCall { template, operands, .. } = plan.blocks()[site as usize].action()
            else { return false };
            match (template.primitive(), operands.as_ref()) {
                (P::SequenceLength, [input]) => *input == row,
                (P::MatrixScalarAccess, [input, _]) if *input == row => {
                    reads_cell = true;
                    true
                }
                _ => false,
            }
        });
        if borrowed && reads_cell {
            views[index] = Some((builder.declare_var(types::I64), builder.declare_var(types::I64)));
        }
    }
    views
}

/// Recognize a single borrowed String generator, one map read per
/// element, and a private builder with no intervening work.
fn map_projections(plan: &Plan) -> Vec<Option<Id>> {
    let facts = plan.facts();
    let mut maps = vec![None; plan.iterations().len()];
    for (id, collection) in plan.collections().iter().enumerate() {
        let Some((iteration, g)) = generator(plan, id as u32) else {
            continue;
        };
        let Some((source, map)) = string_word_lookup(plan, id as u32, g) else {
            continue;
        };
        let schema = |value: Id| plan.values()[value.get() as usize].definition();
        if schema(source).body() != &S::String
            || !matches!(schema(map).body(), S::Map { key, value, .. }
                if key.as_ref() == &S::String && value.as_ref() == &U64)
            || !unrestricted_row(schema(collection.output()), CountKeyKind::U64)
        {
            continue;
        }
        let Ok([definition]) = facts.definition_sites(map.get()) else {
            continue;
        };
        if definition.site().is_some_and(|site| {
            facts.strictly_dominates(site, g.initialize()) != Ok(true)
        }) {
            continue;
        }
        maps[iteration as usize] = Some(map);
    }
    maps
}

// These rows are immutable and read solely as length and checked scalar cells.
// Narrow their physical locations while keeping the source U64 row schema.
fn ascii_byte_rows(
    plan: &Plan,
    maps: &[Option<Id>],
    views: &[Option<(Variable, Variable)>],
) -> Vec<bool> {
    let facts = plan.facts();
    let mut constants = vec![None; plan.values().len()];
    for literal in plan.constants() {
        if let ValueData::U64(word) = literal.constant().data() {
            constants[literal.value().get() as usize] = u8::try_from(*word).ok();
        }
    }
    let mut rows = vec![false; plan.values().len()];
    for (iteration, map) in maps.iter().enumerate() {
        let Some(map) = map else { continue };
        let Loop::Collection(generator) = &plan.iterations()[iteration] else { continue };
        let output = plan.collections()[generator.collection() as usize].output().get() as usize;
        if views[output].is_none() {
            continue;
        }
        let Ok([definition]) = facts.definition_sites(map.get()) else { continue };
        let Some(site) = definition.site() else { continue };
        let Action::LibraryCall { template, operands, .. } = plan.blocks()[site as usize].action()
        else { continue };
        let (entries, rest) = operands.as_chunks::<2>();
        rows[output] = matches!(template.primitive(), P::CompositePack(_))
            && rest.is_empty()
            && entries.iter().all(|pair| constants[pair[1].get() as usize].is_some());
    }
    rows
}

// A decimal conversion used only by stdout can be formatted at publication.
// Other uses retain the ordinary String and the original evaluation point.
fn decimal_effect_words(plan: &Plan) -> Vec<Option<Id>> {
    let facts = plan.facts();
    let mut words = vec![None; plan.values().len()];
    for block in plan.blocks() {
        let Action::LibraryCall { template, operands, output } = block.action() else { continue };
        let [input] = operands.as_ref() else { continue };
        if block.iteration().is_some()
            || template.primitive() != P::ScalarTextConversion
            || template.inputs()[0].body() != &U64
            || template.output().body() != &S::String
            || !matches!(facts.definition_sites(output.get()), Ok([_]))
        {
            continue;
        }
        if facts.read_roles(*output).is_ok_and(|reads| {
            !reads.is_empty() && reads.iter().all(|role| matches!(role, Read::Effect(_)))
        }) {
            words[output.get() as usize] = Some(*input);
        }
    }
    words
}

impl Flow<'_, '_, '_> {
    fn schema(&self, value: Id) -> &Schema {
        self.plan.values()[value.get() as usize].definition()
    }

    fn get(&mut self, value: Id) -> Vec<Value> {
        self.variables[value.get() as usize]
            .iter()
            .map(|&var| self.body.b.use_var(var))
            .collect()
    }

    fn word(&mut self, value: Id) -> Result<Value> {
        let [variable] = self.variables[value.get() as usize].as_slice() else {
            return Err(backend("expected a thin control word"));
        };
        Ok(self.body.b.use_var(*variable))
    }

    fn write(&mut self, id: Id, lanes: &[Value]) -> Result<()> {
        let vars = &self.variables[id.get() as usize];
        if vars.len() != lanes.len() {
            return Err(backend("thin control lane shape differs"));
        }
        for (&var, &lane) in vars.iter().zip(lanes) {
            self.body.b.def_var(var, lane);
        }
        Ok(())
    }

    fn copy(&mut self, from: Id, to: Id) -> Result<()> {
        shapes::validate_move(self.schema(from).body(), self.schema(to).body())?;
        let lanes = self.get(from);
        self.write(to, &lanes)
    }

    fn iconst(&mut self, bits: u64) -> Value {
        self.body.b.ins().iconst(types::I64, bits as i64)
    }

    fn call(&mut self, name: &str, args: &[Value]) -> Result<Value> {
        let func = self.body.c_import(name, 1 + args.len(), Some(types::I64))?;
        let mut arguments = Vec::with_capacity(1 + args.len());
        arguments.push(self.body.host_context()?);
        arguments.extend_from_slice(args);
        let call = self.body.b.ins().call(func, &arguments);
        Ok(self.body.b.inst_results(call)[0])
    }

    fn check_status(&mut self, status: Value) {
        let failed = self.body.b.ins().icmp_imm(IntCC::NotEqual, status, 0);
        self.body.reject(failed, self.body.failure);
    }

    fn full_text(&mut self, owner: Value) -> Result<[Value; 3]> {
        let length = self.call("mech_thin_flow_text_bytes", &[owner])?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, length, -1);
        self.body.reject(invalid, self.body.failure);
        Ok([owner, self.iconst(0), length])
    }

    fn constant_lanes(&mut self, kind: &S, data: &ValueData) -> Result<Vec<Value>> {
        match (kind, data) {
            (S::String, ValueData::String(text)) => {
                let owner = self.body.step(&Step::LiteralText(text.clone()))?;
                Ok(vec![owner, self.iconst(0), self.iconst(text.len() as u64)])
            }
            (S::Tuple(fields), ValueData::Tuple(items)) if fields.len() == items.len() => {
                let mut lanes = Vec::new();
                for (field, item) in fields.iter().zip(items) {
                    lanes.extend(self.constant_lanes(field, item)?);
                }
                Ok(lanes)
            }
            (kind, ValueData::Matrix(matrix)) if words(kind) => {
                use mech_core::snapshot::SequenceView;
                let elements = matrix.elements();
                let count = self.iconst(elements.len() as u64);
                let handle = self.body.handle(Helper::Zeroed, &[count])?;
                if elements.len() != 0 {
                    let bytes = match elements {
                        SequenceView::U64(words) | SequenceView::Index(words) => {
                            words.iter().flat_map(|word| word.to_ne_bytes()).collect::<Vec<_>>()
                        }
                        SequenceView::F64(words) => words.iter()
                            .flat_map(|word| word.bits().to_ne_bytes()).collect(),
                        _ => return Err(backend("invalid thin word vector constant")),
                    };
                    let byte_count = bytes.len() as u64;
                    let source = self.body.static_data(bytes, 8)?;
                    let destination = self.body.handle(Helper::DataMut, &[handle])?;
                    let config = self.body.module.target_config();
                    // A fresh word buffer and the aligned read-only literal
                    // are disjoint, and both have exactly byte_count bytes.
                    self.body.b.emit_small_memory_copy(
                        config, destination, source, byte_count, 8, 8, true, MemFlags::new(),
                    );
                }
                Ok(vec![handle])
            }
            (kind, ValueData::Set(set)) if word_set(kind) => {
                let count = self.iconst(set.elements().len() as u64);
                let handle = self.body.handle(Helper::Zeroed, &[count])?;
                let data = self.body.handle(Helper::DataMut, &[handle])?;
                for (index, element) in set.elements().iter().enumerate() {
                    let ValueData::U64(word) = element.data() else {
                        return Err(backend("invalid thin U64 set constant"));
                    };
                    let offset = index
                        .checked_mul(size_of::<u64>())
                        .and_then(|offset| i32::try_from(offset).ok())
                        .ok_or_else(|| backend("thin set constant is too large"))?;
                    let word = self.iconst(*word);
                    self.body.b.ins().store(MemFlags::new(), word, data, offset);
                }
                Ok(vec![handle])
            }
            (S::Enum { variants, .. }, ValueData::Enum(value)) => {
                let variant = variants
                    .get(value.ordinal() as usize)
                    .ok_or_else(|| backend("invalid thin enum constant ordinal"))?;
                let mut lanes = vec![self.iconst(u64::from(value.ordinal()))];
                match (variant.payload.as_ref(), value.payload()) {
                    (Some(field), Some(value)) => lanes.extend(self.constant_lanes(field, value)?),
                    (None, None) => {}
                    _ => return Err(backend("invalid thin enum constant payload")),
                }
                let width = width(kind)?;
                if width > lanes.len() {
                    lanes.resize(width, self.iconst(0));
                }
                Ok(lanes)
            }
            (S::Option(item), ValueData::Option(option)) => {
                let mut lanes = vec![self.iconst(u64::from(option.is_some()))];
                if let Some(payload) = option.as_deref() {
                    lanes.extend(self.constant_lanes(item, payload)?);
                } else {
                    lanes.resize(width(kind)?, self.iconst(0));
                }
                Ok(lanes)
            }
            (&U128, ValueData::U128(value)) => Ok(vec![
                self.iconst(*value as u64),
                self.iconst((*value >> 64) as u64),
            ]),
            (_, value) => Ok(vec![self.iconst(match value {
                ValueData::Bool(value) => u64::from(*value),
                ValueData::U8(value) => u64::from(*value),
                ValueData::U16(value) => u64::from(*value),
                ValueData::U32(value) => u64::from(*value),
                ValueData::U64(value) => *value,
                ValueData::I64(value) => *value as u64,
                ValueData::Index(value) => *value as u64,
                ValueData::F64(value) => value.bits(),
                _ => return Err(backend("unsupported constant in thin control")),
            })]),
        }
    }

    fn prepare(&mut self, unused_constants: &BTreeSet<usize>) -> Result<()> {
        let plan = self.plan;
        for constant in plan.constants() {
            let index = constant.value().get() as usize;
            if unused_constants.contains(&index) {
                continue;
            }
            let kind = plan.values()[index].definition().body();
            let lanes = self.constant_lanes(kind, constant.constant().data())?;
            self.write(constant.value(), &lanes)?;
        }
        for collection in self.plan.collections() {
            let output = collection.output();
            let kind = self.schema(output).body();
            let set = collection.kind() == mech_engine::ComprehensionKind::Set;
            let supported = match collection.kind() {
                mech_engine::ComprehensionKind::Set => {
                    word_set(kind) && word_set_cardinality(self.schema(output)).is_ok()
                }
                mech_engine::ComprehensionKind::Matrix => buffered(kind),
                _ => false,
            };
            if !matches!(collection.result(), NativeCollectionResult::Materialized) || !supported {
                return Err(backend("thin control requires a materialized word collection"));
            }
            if self.pair_indices.discarded(output) || self.pair_text.discards(output) {
                continue;
            }
            if !set && super::super::lower::only_length_is_used(self.plan, output) {
                self.lengths[output.get() as usize] = true;
            } else {
                self.reserve_buffer(output)?;
            }
        }
        for block in self.plan.blocks() {
            if let Action::LibraryCall {
                template, operands, output,
            } = block.action() {
                if self.singleton_cells[output.get() as usize].is_some()
                    || self.pair_indices.view(*output).is_some()
                    || self.seen_sets.union(*output).is_some()
                    || self.pair_text.union_source(*output).is_some()
                {
                    continue;
                }
                if let Some(producer) = self.seen_sets.difference(*output).and_then(|edit| edit.producer) {
                    self.buffers[output.get() as usize] = Some(self.buffer(producer)?);
                    continue;
                }
                if let Some(lanes) = library::fixed_vector_lanes(plan, template, operands) {
                    let count = operands.len().checked_mul(lanes)
                        .ok_or_else(|| backend("thin fixed vector size overflows"))?;
                    let count = self.iconst(count as u64);
                    let handle = self.body.handle(Helper::Zeroed, &[count])?;
                    self.buffers[output.get() as usize] = Some(handle);
                } else if (word_set(template.output().body())
                    && matches!(
                        template.primitive(),
                        P::MatrixToSetConversion | P::SetUnion | P::SetDifference
                    )) || matches!(
                    template.primitive(),
                    P::SequenceValueSortIndices | P::MatrixRangeAccess
                ) || (self.string_ranges[output.get() as usize].is_none()
                    && library::materializes_word_range(template))
                    || wide::is_widening_conversion(template)
                    || (private_rows::is_replace(template)
                        && !self.private_rows.has_update(operands[0], *output)
                        && !self.private_rows.root_update(*output))
                {
                    self.reserve_buffer(*output)?;
                }
            }
        }
        for output in strings::reusable_text_outputs(plan) {
            if !self.split_words.elides(output) {
                self.text_buffers[output.get() as usize] = Some(self.reserve_text_buffer()?);
            }
        }
        Ok(())
    }

    fn reserve_text_buffer(&mut self) -> Result<Value> {
        let owner = self.call("mech_thin_flow_empty_text", &[])?;
        let missing = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
        self.body.reject(missing, self.body.failure);
        self.body.value_slots += 1;
        Ok(owner)
    }

    fn reserve_buffer(&mut self, output: Id) -> Result<()> {
        if !flat_buffer(self.schema(output).body()) {
            return Err(backend("thin result requires a word buffer"));
        }
        let zero = self.iconst(0);
        let handle = self.body.handle(Helper::Zeroed, &[zero])?;
        self.buffers[output.get() as usize] = Some(handle);
        Ok(())
    }

    fn buffer(&self, output: Id) -> Result<Value> {
        self.buffers[output.get() as usize].ok_or_else(|| backend("missing thin collection buffer"))
    }

    fn action(
        &mut self,
        action: &Action,
        iteration: Option<u32>,
        recursive_entry: Option<FuncId>,
    ) -> Result<()> {
        match action {
            Action::Scalar(Scalar::None) => Ok(()),
            Action::Scalar(Scalar::Copy { source, output }) => self.copy(*source, *output),
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) => {
                let (inputs, result) = op.signature();
                if inputs.len() != operands.len()
                    || self.plan.values()[output.get() as usize].scalar_kind() != Some(result)
                    || !operands.iter().zip(inputs).all(|(id, kind)| {
                        self.plan.values()[id.get() as usize].scalar_kind() == Some(*kind)
                    })
                {
                    return Err(backend("thin scalar operand kind differs"));
                }
                let operands = operands
                    .iter()
                    .map(|&id| self.word(id))
                    .collect::<Result<Vec<_>>>()?;
                let out = primitive(&mut self.body.b, *op, &operands, self.arithmetic_error);
                self.write(*output, &[out])
            }
            Action::LibraryCall {
                template,
                operands,
                output,
            } => self.library(template, operands, *output, iteration),
            Action::RecursiveScalar { function, operands, output } => {
                let id = recursive_entry.ok_or_else(|| backend("missing scalar recursion entry"))?;
                let call = self.body.module.declare_func_in_func(id, self.body.b.func);
                let mut arguments = operands.iter().map(|&id| self.word(id)).collect::<Result<Vec<_>>>()?;
                arguments.push(self.iconst(function.recursion_limit() as u64));
                arguments.push(self.scratch);
                let invocation = self.body.b.ins().call(call, &arguments);
                let status = self.body.b.inst_results(invocation)[0];
                let arithmetic = self.body.b.ins().icmp_imm(IntCC::Equal, status, STATUS_ARITHMETIC as i64);
                let next = self.body.b.create_block();
                self.body.b.ins().brif(arithmetic, self.arithmetic_error, &[status.into()], next, &[]);
                self.body.b.switch_to_block(next);
                let invariant = self.body.b.ins().icmp_imm(IntCC::Equal, status, STATUS_INTEGRITY as i64);
                self.body.reject(invariant, self.integrity_error);
                self.check_status(status);
                let value = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0);
                self.write(*output, &[value])
            }
            Action::Structural {
                source,
                path,
                observation,
                output,
            } => {
                let mut offset = 0;
                let plan = self.plan;
                let mut field = plan.values()[source.get() as usize].definition().body();
                for step in path {
                    match (step, field) {
                        (NativeStructuralStep::TupleItem { ordinal }, S::Tuple(items)) => {
                            let ordinal = *ordinal as usize;
                            field = items.get(ordinal).ok_or_else(|| backend("thin tuple field is unavailable"))?;
                            for before in &items[..ordinal] {
                                offset += width(before)?;
                            }
                        }
                        (NativeStructuralStep::EnumPayload { ordinal }, S::Enum { variants, .. }) => {
                            field = variants
                                .get(*ordinal as usize)
                                .and_then(|variant| variant.payload.as_ref())
                                .ok_or_else(|| backend("thin enum payload is unavailable"))?;
                            let tag = self.get(*source)[offset];
                            let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, tag, i64::from(*ordinal));
                            self.body.reject(wrong, self.body.failure);
                            offset += 1;
                        }
                        (NativeStructuralStep::OptionPayload {}, S::Option(item)) => {
                            let present = self.get(*source)[offset];
                            let absent = self.body.b.ins().icmp_imm(IntCC::Equal, present, 0);
                            self.body.reject(absent, self.body.failure);
                            field = item;
                            offset += 1;
                        }
                        _ => return Err(backend("unsupported thin structural step")),
                    }
                }
                if let NativeStructuralObservation::EnumOrdinal { ordinal } = observation {
                    if !matches!(field, S::Enum { .. }) {
                        return Err(backend("thin enum tag requires an enum field"));
                    }
                    let tag = self.get(*source)[offset];
                    let matched = self.body.b.ins().icmp_imm(IntCC::Equal, tag, i64::from(*ordinal));
                    let word = self.body.b.ins().uextend(types::I64, matched);
                    return self.write(*output, &[word]);
                }
                if let NativeStructuralObservation::OptionPresent = observation {
                    if !matches!(field, S::Option(_)) {
                        return Err(backend("thin optional test requires an optional field"));
                    }
                    let present = self.get(*source)[offset];
                    return self.write(*output, &[present]);
                }
                if let NativeStructuralObservation::StringEqual { peer } = observation {
                    if field != &S::String {
                        return Err(backend("thin string pattern requires a string field"));
                    }
                    let source = self.get(*source);
                    let peer = self.get(*peer);
                    let equal = self.equal_text(&source[offset..offset + 3], &peer)?;
                    return self.write(*output, &[equal]);
                }
                if !matches!(
                    observation,
                    NativeStructuralObservation::CanonicalValue | NativeStructuralObservation::U64
                ) || width(field)? != self.variables[output.get() as usize].len()
                {
                    return Err(backend("unsupported thin structural observation"));
                }
                shapes::validate_move(field, self.schema(*output).body())?;
                let result = self.get(*source);
                self.write(
                    *output,
                    &result[offset..offset + width(self.schema(*output).body())?],
                )
            }
            Action::CollectionBegin { collection } => {
                let collection = &self.plan.collections()[*collection as usize];
                let output = collection.output();
                if self.pair_indices.discarded(output) || self.pair_text.discards(output)
                    || self.pair_text.prebuilds(output)
                    || self.filters_pair_counts(collection.generators())
                {
                    return Ok(());
                }
                let zero = self.iconst(0);
                if self.lengths[output.get() as usize] {
                    return self.write(output, &[zero]);
                }
                let handle = self.buffer(output)?;
                let status = self.body.raw(Helper::Truncate, &[handle, zero])?;
                self.check_status(status);
                Ok(())
            }
            Action::CollectionPush { collection, value } => {
                let output = self.plan.collections()[*collection as usize].output();
                if self.pair_indices.discarded(output) || self.pair_text.discards(output) {
                    return Ok(());
                }
                if self.lengths[output.get() as usize] {
                    let count = self.word(output)?;
                    let lanes = self.buffer_lanes(output)?;
                    let limit = (isize::MAX as i64 / size_of::<u64>() as i64) / lanes;
                    let full =
                        self.body
                            .b
                            .ins()
                            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, limit);
                    self.body.reject(full, self.body.failure);
                    let next = self.body.b.ins().iadd_imm(count, 1);
                    return self.write(output, &[next]);
                }
                let handle = self.buffer(output)?;
                let lanes = self.get(*value);
                if lanes.len() != self.buffer_lanes(output)? as usize {
                    return Err(backend("thin collection element lane count differs"));
                }
                let status = if let [lane] = lanes.as_slice()
                    && self.seen_sets.collecting(output).is_none()
                {
                    self.call("mech_thin_flow_push", &[handle, *lane])?
                } else {
                    let count = self.iconst(lanes.len() as u64);
                    for (index, lane) in lanes.into_iter().enumerate() {
                        let offset = i32::try_from(index * size_of::<u64>())
                            .map_err(|_| backend("thin tuple scratch offset exceeds the address range"))?;
                        self.body.b.ins().store(MemFlags::trusted(), lane, self.scratch, offset);
                    }
                    self.push_span(output, self.scratch, count)?
                };
                self.check_status(status);
                Ok(())
            }
            Action::CollectionFinish { collection } => {
                let collection = &self.plan.collections()[*collection as usize];
                let output = collection.output();
                if self.lengths[output.get() as usize] || self.pair_indices.discarded(output)
                    || self.pair_text.discards(output)
                {
                    return Ok(());
                }
                let handle = self.buffer(output)?;
                if collection.kind() == mech_engine::ComprehensionKind::Set {
                    if !self.pair_indices.result_is_indexed(collection.generators())
                        && !self.filters_pair_counts(collection.generators())
                    {
                        let status = self.call("mech_thin_flow_deduplicate_words", &[handle])?;
                        self.check_status(status);
                    }
                    if let Some(count) = word_set_cardinality(self.schema(output))? {
                        let length = self.body.raw(Helper::Length, &[handle])?;
                        let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, count as i64);
                        self.body.reject(wrong, self.body.failure);
                    }
                }
                let index = output.get() as usize;
                if !self.ascii_byte_rows[index]
                    && let Some((pointer_var, length_var)) = self.stable_word_views[index]
                {
                    let pointer = self.body.handle(Helper::Data, &[handle])?;
                    let length = self.body.raw(Helper::Length, &[handle])?;
                    self.body.b.def_var(pointer_var, pointer);
                    self.body.b.def_var(length_var, length);
                }
                self.finish_pair_indices(output, handle)?;
                self.write(output, &[handle])
            }
            Action::PrepareU64Range { iteration } => self.prepare_range(*iteration),
            Action::Initialize { iteration } => self.initialize(*iteration),
            Action::CollectionElement { iteration } => self.element(*iteration),
            Action::Latch { iteration } => self.latch(*iteration),
            other => Err(backend(format!(
                "unsupported thin control action {other:?}"
            ))),
        }
    }

    fn prepare_range(&mut self, iteration: u32) -> Result<()> {
        let Loop::Collection(generator) = &self.plan.iterations()[iteration as usize] else {
            return Err(backend("thin range needs a collection generator"));
        };
        let Source::U64Range(range) = generator.source() else {
            return Err(backend(
                "thin range cursor requires an inclusive or exclusive range",
            ));
        };
        let [first, last] = *range.operands();
        let first = self.word(first)?;
        let last = self.word(last)?;
        let b = &mut self.body.b;
        let (count, descending) = b.ins().usub_overflow(last, first);
        self.body.reject(descending, self.body.failure);
        let inclusive = match range.template().primitive() {
            P::RangeInclusive => true,
            P::RangeExclusive => false,
            _ => return Err(backend("unsupported thin cursor range")),
        };
        let count = if inclusive {
            let one = self.iconst(1);
            let (count, overflow) = self.body.b.ins().uadd_overflow(count, one);
            self.body.reject(overflow, self.body.failure);
            count
        } else {
            count
        };
        let maximum = (isize::MAX as u64 / size_of::<u64>() as u64) as i64;
        let b = &mut self.body.b;
        let empty = b.ins().icmp_imm(IntCC::Equal, count, 0);
        let too_large = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, count, maximum);
        let invalid = b.ins().bor(empty, too_large);
        self.body.reject(invalid, self.body.failure);
        if let S::Matrix { dimensions, .. } = range.template().output().body()
            && let [D::Constant(1), D::Constant(exact)] = dimensions.as_ref()
        {
            let invalid = self
                .body
                .b
                .ins()
                .icmp_imm(IntCC::NotEqual, count, *exact as i64);
            self.body.reject(invalid, self.body.failure);
        } else if !super::super::lower::is_open_u64_row(range.template().output()) {
            return Err(backend("unsupported thin range output shape"));
        }
        let frame = self.iterations[iteration as usize];
        self.body.b.def_var(frame.first, first);
        self.body.b.def_var(frame.limit, count);
        Ok(())
    }

    fn filters_pair_counts(&self, generators: &[u32]) -> bool {
        matches!(generators, [iteration] if self.pair_count_filters[*iteration as usize].is_some())
    }

    fn initialize(&mut self, iteration: u32) -> Result<()> {
        let frame = self.iterations[iteration as usize];
        let zero = self.iconst(0);
        let plan = &self.plan.iterations()[iteration as usize];
        if let Some(query) = self.pair_indices.query_at(iteration) {
            let Loop::Collection(generator) = plan else {
                return Err(backend("thin pair query requires a collection generator"));
            };
            let output = self.plan.collections()[generator.collection() as usize].output();
            return self.query_pair_index(query, output);
        }
        if let Some(pairs) = self.pair_text.inputs[iteration as usize] {
            if matches!(pairs, pair_text::Input::Ready) {
                return Ok(());
            }
            let Loop::Collection(generator) = plan else {
                return Err(backend("thin word pairs require a collection generator"));
            };
            let output = self.plan.collections()[generator.collection() as usize].output();
            if let Some(target) = self.buffers[output.get() as usize] {
                let status = match pairs {
                    pair_text::Input::Ready => unreachable!("ready thin pairs handled above"),
                    pair_text::Input::FoldedPairs {
                        lines, line_separator, item_separator, labels, include_targets,
                    } => {
                        let [owner, start, length] = self.get(lines).try_into()
                            .map_err(|_| backend("invalid thin line span"))?;
                        let labels = self.buffer(labels)?;
                        let delimiters = self.iconst(u64::from(line_separator)
                            | (u64::from(item_separator) << 8)
                            | (u64::from(include_targets) << 16));
                        if let Some(index) = self.prebuilt_index(output) {
                            self.call("mech_thin_flow_parse_indexed_pairs",
                                &[index, target, labels, owner, start, length, delimiters])?
                        } else {
                            self.call("mech_thin_flow_parse_flat_pairs",
                                &[target, labels, owner, start, length, delimiters])?
                        }
                    }
                    pair_text::Input::ParsePairs { rows, separator } => {
                        let rows = self.word(rows)?;
                        let separator = self.iconst(u64::from(separator));
                        self.call("mech_thin_flow_parse_pair_rows", &[target, rows, separator])?
                    }
                    pair_text::Input::SplitLines { lines, separator } => {
                        let [owner, start, length] = self.get(lines).try_into()
                            .map_err(|_| backend("invalid thin line span"))?;
                        let separator = self.iconst(u64::from(separator));
                        self.call("mech_thin_flow_split_pair_lines", &[target, owner, start, length, separator])?
                    }
                };
                self.check_status(status);
                return Ok(());
            }
        }
        if let Some(filter) = self.pair_count_filters[iteration as usize] {
            let Loop::Collection(generator) = plan else {
                return Err(backend("thin pair count filter requires a collection generator"));
            };
            let output = self.plan.collections()[generator.collection() as usize].output();
            return self.filter_pair_counts(filter, output);
        }
        if let Some(expansion) = self.frontier_expansions[iteration as usize] {
            let Loop::Collection(generator) = plan else {
                return Err(backend("thin frontier expansion requires a collection generator"));
            };
            let output = self.plan.collections()[generator.collection() as usize].output();
            return self.expand_pair_frontier(expansion, output);
        }
        let position = match plan {
            Loop::Tail(tail) => {
                return self.transfer_carrier(iteration, tail.seed(), tail.carrier(), false);
            }
            Loop::Collection(generator) => match generator.source() {
                Source::U64Range(_) => {
                    if let Some(element) = self.uniform_words[iteration as usize] {
                        let output = self.plan.collections()[generator.collection() as usize].output();
                        let count = self.body.b.use_var(frame.limit);
                        if self.lengths[output.get() as usize] {
                            self.write(output, &[count])?;
                        } else {
                            let handle = self.buffer(output)?;
                            let value = self.word(element)?;
                            let status = self.call("mech_thin_flow_fill_words", &[handle, count, value])?;
                            self.check_status(status);
                        }
                        // The checked range was consumed by the uniform fill.
                        count
                    } else {
                        zero
                    }
                }
                Source::Value(value) if self.singleton_cells[value.get() as usize].is_some() => {
                    let one = self.iconst(1);
                    self.body.b.def_var(frame.limit, one);
                    zero
                }
                Source::Value(value) if self.pair_indices.view(*value).is_some() => {
                    let (pointer, length) = self.pair_indices.view(*value).expect("proved thin pair range");
                    let data = self.body.b.use_var(pointer);
                    let count = self.body.b.use_var(length);
                    if self.pair_indices.appends(iteration) {
                        let output = self.plan.collections()[generator.collection() as usize].output();
                        let status = self.push_span(output, data, count)?;
                        self.check_status(status);
                    }
                    self.body.b.def_var(frame.first, data);
                    self.body.b.def_var(frame.limit, count);
                    zero
                }
                Source::Value(value) if flat_buffer(self.schema(*value).body()) => {
                    let handle = self.word(*value)?;
                    let count = self.buffer_length(*value, handle)?;
                    self.body.b.def_var(frame.limit, count);
                    self.body.b.def_var(frame.owner, handle);
                    if self.has_stable_word_source(iteration, *value) {
                        let pointer = self.body.handle(Helper::Data, &[handle])?;
                        self.body.b.def_var(frame.first, pointer);
                    }
                    zero
                }
                Source::Value(_) if self.split_words.generator(iteration).is_some() => {
                    let split = self.split_words.generator(iteration).expect("proved thin word split");
                    let [owner, start, length] = self.get(split.input).try_into()
                        .map_err(|_| backend("invalid thin word split source span"))?;
                    let separator = self.iconst(u64::from(split.separator));
                    let skip = self.call("mech_thin_flow_first_word", &[owner, start, length, separator])?;
                    let bad = self.body.b.ins().icmp_imm(IntCC::Equal, skip, -1);
                    self.body.reject(bad, self.body.failure);
                    let limit = self.body.b.ins().iadd(start, length);
                    self.body.b.def_var(frame.owner, owner);
                    self.body.b.def_var(frame.first, start);
                    self.body.b.def_var(frame.limit, limit);
                    self.body.b.ins().iadd(start, skip)
                }
                Source::Value(value)
                    if self.schema(*value).body() == &S::String
                        || lines(self.schema(*value).body()) =>
                {
                    let [owner, start, length] = self
                        .get(*value)
                        .try_into()
                        .map_err(|_| backend("invalid thin text source"))?;
                    let limit = self.body.b.ins().iadd(start, length);
                    self.body.b.def_var(frame.owner, owner);
                    self.body.b.def_var(frame.first, start);
                    self.body.b.def_var(frame.limit, limit);
                    if let Some(map) = self.ascii_projections[iteration as usize] {
                        let output = self.plan.collections()[generator.collection() as usize].output();
                        if !self.lengths[output.get() as usize] {
                            let buffer = self.buffer(output)?;
                            let table = self.word(map)?;
                            let index = output.get() as usize;
                            if self.ascii_byte_rows[index] {
                                let length = self.call(
                                    "mech_thin_flow_map_ascii_bytes",
                                    &[buffer, owner, start, length, table, self.scratch],
                                )?;
                                let (pointer_var, length_var) = self.stable_word_views[index]
                                    .ok_or_else(|| backend("thin byte row lacks a stable view"))?;
                                let failed = self.body.b.ins().icmp_imm(IntCC::Equal, length, -1);
                                self.body.reject(failed, self.body.failure);
                                let pointer = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0);
                                self.body.b.def_var(pointer_var, pointer);
                                self.body.b.def_var(length_var, length);
                            } else {
                                let status = self.call(
                                    "mech_thin_flow_map_ascii_words",
                                    &[buffer, owner, start, length, table],
                                )?;
                                self.check_status(status);
                            }
                            // The proved builder is already full. Continue via
                            // its ordinary empty-loop exit and publication.
                            limit
                        } else {
                            start
                        }
                    } else {
                        start
                    }
                }
                _ => return Err(backend("unsupported thin generator source")),
            },
            Loop::Iteration(_) => return Err(backend("unsupported thin counted carrier")),
        };
        self.body.b.def_var(frame.cursor, position);
        Ok(())
    }

    fn element(&mut self, iteration: u32) -> Result<()> {
        let frame = self.iterations[iteration as usize];
        let Loop::Collection(generator) = &self.plan.iterations()[iteration as usize] else {
            return Err(backend("thin element needs an owned generator"));
        };
        let output = generator
            .element()
            .ok_or_else(|| backend("thin generator has no element lane"))?;
        let cursor = self.body.b.use_var(frame.cursor);
        match generator.source() {
            Source::U64Range(_) => {
                let first = self.body.b.use_var(frame.first);
                let word = self.body.b.ins().iadd(first, cursor);
                self.write(output, &[word])
            }
            Source::Value(value) if self.singleton_cells[value.get() as usize].is_some() => {
                let cell = self.singleton_cells[value.get() as usize].expect("proved thin cell");
                self.copy(cell, output)
            }
            Source::Value(value) if self.pair_indices.view(*value).is_some() => {
                let pointer = self.body.b.use_var(frame.first);
                let value = self.native_word_at(pointer, cursor);
                self.write(output, &[value])
            }
            Source::Value(value) if flat_buffer(self.schema(*value).body()) => {
                let lanes = if self.has_stable_word_source(iteration, *value) {
                    // The generator header has bounded this cursor by the same
                    // checked buffer length for the lifetime of the borrow.
                    let pointer = self.body.b.use_var(frame.first);
                    self.load_buffer_element(pointer, cursor, self.buffer_lanes(*value)?)
                } else {
                    let handle = self.body.b.use_var(frame.owner);
                    self.buffer_element(*value, handle, cursor)?
                };
                self.write(output, &lanes)
            }
            Source::Value(value)
                if self.split_words.generator(iteration).is_some()
                    || self.schema(*value).body() == &S::String
                    || lines(self.schema(*value).body()) =>
            {
                let mode = self.split_words.generator(iteration).map_or_else(
                    || u64::from(lines(self.schema(*value).body())),
                    |split| u64::from(split.separator) + 2,
                );
                let mode = self.iconst(mode);
                let first = self.body.b.use_var(frame.first);
                let owner = self.body.b.use_var(frame.owner);
                let limit = self.body.b.use_var(frame.limit);
                let next = self.call(
                    "mech_thin_flow_text_element",
                    &[owner, first, cursor, limit, mode, self.scratch],
                )?;
                let failed = self.body.b.ins().icmp_imm(IntCC::Equal, next, 0);
                self.body.reject(failed, self.body.failure);
                self.body.b.def_var(frame.next, next);
                let lanes = [0, 8, 16].map(|offset| {
                    self.body
                        .b
                        .ins()
                        .load(types::I64, MemFlags::new(), self.scratch, offset)
                });
                self.write(output, &lanes)
            }
            _ => Err(backend("unsupported thin generator element")),
        }
    }

    fn has_stable_word_source(&self, iteration: u32, source: Id) -> bool {
        let owner = match self.plan.value_scopes()[source.get() as usize] {
            Scope::Immutable { iteration: None } => return true,
            Scope::Immutable { iteration: Some(owner) } | Scope::Carrier { iteration: owner } => owner,
        };
        // Local word buffers are private to their producer. The lifetime check
        // has already proved their borrows stay in scope. An ancestor producer
        // or carrier cannot reset its storage while this generator is active.
        let mut parent = self.plan.iterations()[iteration as usize].as_ref().parent();
        while let Some(ancestor) = parent {
            if ancestor == owner {
                return true;
            }
            parent = self.plan.iterations()[ancestor as usize].as_ref().parent();
        }
        false
    }

    fn buffer_lanes(&self, row: Id) -> Result<i64> {
        let element = match self.schema(row).body() {
            S::Matrix { element, .. } => element,
            body @ S::Set { element, .. } if word_set(body) => element,
            _ => return Err(backend("thin buffer requires a matrix or a U64 set")),
        };
        let lanes = width(element)?;
        i64::try_from(lanes)
            .ok()
            .filter(|&lanes| lanes > 0)
            .ok_or_else(|| backend("invalid thin buffer element width"))
    }

    fn buffer_length(&mut self, row: Id, handle: Value) -> Result<Value> {
        if let Some((_, length)) = self.stable_word_views[row.get() as usize] {
            return Ok(self.body.b.use_var(length));
        }
        let lanes = self.buffer_lanes(row)?;
        let length = self.body.raw(Helper::Length, &[handle])?;
        Ok(if lanes == 1 {
            length
        } else {
            self.body.b.ins().udiv_imm(length, lanes)
        })
    }

    fn buffer_element(&mut self, row: Id, handle: Value, index: Value) -> Result<Vec<Value>> {
        let lanes = self.buffer_lanes(row)?;
        if lanes == 1 {
            return Ok(vec![self.checked_word_at(handle, index)?]);
        }
        let length = self.buffer_length(row, handle)?;
        let out_of_range = self.body.b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, index, length);
        self.body.reject(out_of_range, self.body.failure);
        let pointer = self.body.handle(Helper::Data, &[handle])?;
        Ok(self.load_buffer_element(pointer, index, lanes))
    }

    fn load_buffer_element(&mut self, pointer: Value, index: Value, lanes: i64) -> Vec<Value> {
        let start = self.body.b.ins().imul_imm(index, lanes);
        (0..lanes)
            .map(|offset| {
                let lane = self.body.b.ins().iadd_imm(start, offset);
                self.native_word_at(pointer, lane)
            })
            .collect()
    }

    fn equal_text(&mut self, left: &[Value], right: &[Value]) -> Result<Value> {
        let operands = left.iter().chain(right).copied().collect::<Vec<_>>();
        let result = self.call("mech_thin_flow_string_equal", &operands)?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, result, -1);
        self.body.reject(invalid, self.body.failure);
        Ok(result)
    }

    fn checked_word_at(&mut self, handle: Value, index: Value) -> Result<Value> {
        let length = self.body.raw(Helper::Length, &[handle])?;
        let out_of_range = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, index, length);
        self.body.reject(out_of_range, self.body.failure);
        let pointer = self.body.handle(Helper::Data, &[handle])?;
        Ok(self.native_word_at(pointer, index))
    }

    fn push_span(&mut self, output: Id, data: Value, count: Value) -> Result<Value> {
        let target = self.buffer(output)?;
        if let Some(membership) = self.seen_sets.collecting(output) {
            let membership = self.word(membership)?;
            self.call("mech_thin_flow_push_unseen", &[target, membership, data, count])
        } else {
            self.call("mech_thin_flow_push_lanes", &[target, data, count])
        }
    }

    fn native_word_at(&mut self, pointer: Value, index: Value) -> Value {
        let offset = self.body.b.ins().ishl_imm(index, 3);
        let address = self.body.b.ins().iadd(pointer, offset);
        self.body
            .b
            .ins()
            .load(types::I64, MemFlags::new(), address, 0)
    }

    fn latch(&mut self, iteration: u32) -> Result<()> {
        let frame = self.iterations[iteration as usize];
        let next = match &self.plan.iterations()[iteration as usize] {
            Loop::Tail(tail) => {
                return self.transfer_carrier(iteration, tail.next(), tail.carrier(), true);
            }
            Loop::Collection(generator) => match generator.source() {
                Source::Value(value)
                    if self.split_words.generator(iteration).is_some()
                        || self.schema(*value).body() == &S::String
                        || lines(self.schema(*value).body()) =>
                {
                    self.body.b.use_var(frame.next)
                }
                _ => {
                    let current = self.body.b.use_var(frame.cursor);
                    self.body.b.ins().iadd_imm(current, 1)
                }
            },
            Loop::Iteration(_) => return Err(backend("unsupported thin counted carrier")),
        };
        self.body.b.def_var(frame.cursor, next);
        Ok(())
    }

    fn terminate(&mut self, term: Term) -> Result<()> {
        let mut jump = |target: Block| {
            self.body.b.ins().jump(target, &[]);
        };
        match term {
            Term::Scalar(End::Complete) => jump(self.completed),
            Term::Scalar(End::Reject) => jump(self.body.failure),
            Term::Scalar(End::IntegrityFailure) => jump(self.integrity_error),
            Term::Scalar(End::Jump(next)) => jump(self.blocks[next as usize]),
            Term::TailHeader { body, .. } => jump(self.blocks[body as usize]),
            Term::Scalar(End::Branch { condition, yes, no }) => {
                let condition = self.word(condition)?;
                let condition = self.body.b.ins().icmp_imm(IntCC::NotEqual, condition, 0);
                self.branch(condition, yes, no);
            }
            Term::Scalar(End::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                let kind = self.plan.values()[left.get() as usize]
                    .scalar_kind()
                    .ok_or_else(|| backend("thin literal branch requires a scalar"))?;
                let left = self.word(left)?;
                let right = self.word(right)?;
                let condition = literal_equal(&mut self.body.b, kind, left, right);
                self.branch(condition, yes, no);
            }
            Term::Header {
                iteration,
                body,
                exit,
            } => {
                let index = iteration as usize;
                if let Loop::Collection(generator) = &self.plan.iterations()[index] {
                    let output = self.plan.collections()[generator.collection() as usize].output();
                    // Initialization has already filled this builder and checked every
                    // mapped element. Keep the normal publication block only.
                    if self.uniform_words[index].is_some()
                        || self.pair_indices.query_at(iteration).is_some()
                        || self.pair_indices.appends(iteration)
                        || self.frontier_expansions[index].is_some()
                        || self.pair_count_filters[index].is_some()
                        || matches!(self.pair_text.inputs[index], Some(pair_text::Input::Ready))
                        || (self.pair_text.inputs[index].is_some() && self.buffers[output.get() as usize].is_some())
                        || (self.ascii_projections[index].is_some()
                            && !self.lengths[output.get() as usize])
                    {
                        self.body.b.ins().jump(self.blocks[exit as usize], &[]);
                        return Ok(());
                    }
                }
                let frame = self.iterations[index];
                let position = self.body.b.use_var(frame.cursor);
                let limit = self.body.b.use_var(frame.limit);
                let more = self
                    .body
                    .b
                    .ins()
                    .icmp(IntCC::UnsignedLessThan, position, limit);
                self.branch(more, body, exit);
            }
        }
        Ok(())
    }

    fn branch(&mut self, condition: Value, yes: u32, no: u32) {
        self.body.b.ins().brif(
            condition,
            self.blocks[yes as usize],
            &[],
            self.blocks[no as usize],
            &[],
        );
    }
}
