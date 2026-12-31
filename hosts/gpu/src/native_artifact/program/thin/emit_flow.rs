//! Lower canonical control directly to CLIF. Numeric locals are SSA words.
//! Repeated collection builders reuse one compiler-selected buffer each.
use super::super::Helper;
use super::{Body, Result, Step};
use crate::native_artifact::abi::{STATUS_ARITHMETIC, STATUS_INTEGRITY};
use crate::native_artifact::compiler::{backend, f64_arithmetic, f64_unary, primitive};
use crate::native_artifact::control_compiler::literal_equal;
use crate::native_artifact::program::prepare::collection_reductions::{generator, string_word_lookup};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use cranelift_frontend::Variable;
use cranelift_module::{FuncId, Module};
use mech_core::{
    CardinalitySpec, DimensionExpr as D, FloatWidth, IntegerWidth, Schema, SchemaBody as S, ValueData,
};
use mech_engine::resident::collection_reductions::{CountKeyKind, unrestricted_row};
use mech_engine::artifact::is_u64_row_key as row_key;
use mech_engine::native_artifact::NativeScalarOp;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as P, NativeCollectionResult, NativeCollectionSource as Source,
    NativeControlLoop as Loop, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeIterationValueScope as Scope, NativeMatchAction as Scalar, NativeMatchTerminator as End,
    NativeMatchValue as Id, NativeProgramArtifactPlan as Plan, NativeProgramFacts, NativeProgramLibraryTemplate,
    NativeProgramProducerRole as Producer, NativeProgramReadRole as Read,
    NativeScalarKind, NativeStructuralObservation, NativeStructuralStep,
};
use std::collections::BTreeSet;

#[path = "flow_assertion_bounds.rs"]
mod assertion_bounds;
#[path = "flow_matrix.rs"]
mod matrix;
#[path = "flow_indicator.rs"]
mod indicator;
#[path = "flow_row_banks.rs"]
mod row_banks;
#[path = "flow_inline_suffix.rs"]
mod inline_suffix;
#[path = "flow_word_fields.rs"]
mod word_fields;
#[path = "flow_integer_rows.rs"]
mod integer_rows;
#[path = "flow_carriers.rs"]
mod carriers;
#[path = "flow_library.rs"]
mod library;
#[path = "flow_line_prefix.rs"]
mod line_prefix;
#[path = "flow_numeric_bounds.rs"]
mod numeric_bounds;
#[path = "flow_maps.rs"]
mod maps;
#[path = "flow_map_ownership.rs"]
mod map_ownership;
#[path = "private_rows.rs"]
mod private_rows;
#[path = "flow_pair_index.rs"]
mod pair_index;
#[path = "flow_csr.rs"]
mod csr;
#[path = "flow_group.rs"]
mod group;
#[path = "flow_path_cache.rs"]
mod path_cache;
#[path = "flow_invariant_rows.rs"]
mod invariant_rows;
#[path = "flow_scan.rs"]
mod scan;
#[path = "flow_relaxation.rs"]
mod relaxation;
#[path = "flow_layer_search.rs"]
mod layer_search;
#[path = "flow_pair_text.rs"]
mod pair_text;
#[path = "flow_lifetime.rs"]
mod lifetime;
#[path = "flow_shapes.rs"]
mod shapes;
#[path = "flow_reverse_text.rs"]
mod reverse_text;
#[path = "flow_strings.rs"]
mod strings;
#[path = "flow_text_join.rs"]
mod text_join;
#[path = "flow_text_rows.rs"]
mod text_rows;
#[path = "flow_tables.rs"]
mod tables;
#[path = "flow_split_words.rs"]
mod split_words;
#[path = "flow_decimal_text.rs"]
mod decimal_text;
#[path = "flow_seen_sets.rs"]
mod seen_sets;
#[path = "flow_wide.rs"]
mod wide;

const U64: S = S::UnsignedInteger(IntegerWidth::W64);
const I64: S = S::SignedInteger(IntegerWidth::W64);
const F64: S = S::FloatingPoint(FloatWidth::W64);
const U128: S = S::UnsignedInteger(IntegerWidth::W128);

fn words(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if matches!(element.as_ref(), &U64 | &I64 | &F64 | S::Index | S::Bool)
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

fn pair_set(body: &S) -> bool {
    matches!(body, S::Set { element, .. } if maps::pair_key(element))
}

fn row_set(body: &S) -> bool {
    matches!(body, S::Set { element, .. } if row_key(element))
}

fn set_buffer(body: &S) -> bool {
    word_set(body) || pair_set(body) || row_set(body)
}

fn word_set_cardinality(schema: &Schema) -> Result<Option<u64>> {
    let S::Set { cardinality, .. } = schema.body() else {
        return Err(backend("thin set requires a Set schema"));
    };
    if row_set(schema.body()) {
        return match cardinality {
            CardinalitySpec::Exact(D::Constant(count)) => Ok(Some(*count)),
            CardinalitySpec::Exact(D::Parameter(id))
                if schema.dimension_parameters().get(id.get() as usize).is_some_and(|parameter|
                    parameter.lifetime() == mech_core::DimensionLifetime::Turn
                        && parameter.lower_bound() == &D::Constant(0)
                        && parameter.upper_bound().is_none()) => Ok(None),
            CardinalitySpec::Dynamic { upper_bound: None } => Ok(None),
            _ => Err(backend("unsupported thin row set cardinality")),
        };
    }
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
    buffered(body) || shapes::open_words(body) || set_buffer(body) || maps::payload(body).is_some()
        || maps::coordinate_map(body)
}

fn lines(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if element.as_ref() == &S::String && dimensions.len() == 2
            && dimensions[0] == D::Constant(1))
}

fn width(body: &S) -> Result<usize> {
    Ok(match body {
        S::String => 3,
        S::Id => 1,
        S::Table { columns, .. } => tables::width(columns)?,
        body if matrix::is_text_vector(body) => 3,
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
                || matrix::is_word_matrix(other)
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

enum Lanes {
    Variables(Vec<Variable>),
    Constant { width: usize, values: Vec<Value> },
}

impl Lanes {
    fn variables(&self) -> Result<&[Variable]> {
        match self {
            Self::Variables(variables) => Ok(variables),
            Self::Constant { .. } => Err(backend("thin control cannot write a constant")),
        }
    }
}

struct Flow<'a, 'm, 'f> {
    body: &'a mut Body<'m, 'f>,
    plan: &'a Plan,
    facts: &'a NativeProgramFacts<'a>,
    lanes: Vec<Lanes>,
    buffers: Vec<Option<Value>>,
    result_buffers: Vec<Vec<(usize, Value)>>,
    csr_indexes: Vec<Option<Value>>,
    rotating_buffers: Vec<Option<carriers::RotatingBuffer>>,
    carriers: Vec<Option<carriers::Storage>>,
    private_rows: private_rows::Rows,
    private_maps: map_ownership::Edits,
    pair_map_reads: maps::PairMapReads,
    pair_indices: pair_index::Indices,
    prebuilt_indexes: Vec<bool>,
    packed_indexes: Vec<bool>,
    frontier_expansions: Vec<Option<pair_index::Expansion>>,
    layer_searches: Vec<Option<layer_search::Search>>,
    canonical_set_builders: Vec<Option<library::CanonicalSetBuilder>>,
    tagged_set_unions: Vec<Option<library::TaggedSetUnion>>,
    pair_count_filters: Vec<Option<pair_index::CountFilter>>,
    pair_text: pair_text::Batches,
    seen_sets: seen_sets::Edits,
    invariant_lanes: Vec<Vec<usize>>,
    invariant_word_views: carriers::WordViews,
    collection_word_views: carriers::CollectionWordViews,
    stable_word_views: Vec<Option<(Variable, Variable)>>,
    set_prefixes: Vec<Option<StackSlot>>,
    singleton_cells: Vec<Option<Id>>,
    lengths: Vec<bool>,
    first_elements: Vec<Option<Variable>>,
    matrix_blocks: Vec<Option<Variable>>,
    // A sum-only row carries the running word instead of a buffer handle.
    sum_overflow: Vec<Option<Variable>>,
    full_row_writes: Vec<Option<Variable>>,
    row_banks: row_banks::Banks,
    row_batches: Vec<Option<row_banks::Batch>>,
    text_joins: Vec<Option<text_join::Join>>,
    indexed_join_selections: Vec<bool>,
    matrix_histograms: Vec<Option<text_rows::MatrixHistogram>>,
    indexed_matrices: Vec<bool>,
    ascii_projections: Vec<Option<Id>>,
    ascii_byte_rows: Vec<bool>,
    decimal_effect_words: Vec<Option<Id>>,
    uniform_words: Vec<Option<Id>>,
    string_ranges: Vec<Option<strings::Endpoints>>,
    reverse_text: reverse_text::Concats,
    split_words: split_words::Splits,
    word_views: split_words::Views,
    cached_stdin_lines: Option<Id>,
    assertion_bounds: assertion_bounds::Bounds,
    text_ops: decimal_text::TextOps,
    line_prefix: line_prefix::Searches,
    borrowed_root_text: bool,
    inline_reverse_line: Option<(Id, Value)>,
    text_buffers: Vec<Option<Value>>,
    root_text_rows: Vec<Option<Variable>>,
    iterations: Vec<Iteration>,
    blocks: Vec<Block>,
    arithmetic_error: Block,
    scalar_proofs: Vec<numeric_bounds::Proof>,
    completed: Block,
    integrity_error: Block,
    scratch: Value,
}

fn short_text_literal_is_immediate(plan: &Plan, id: Id, roles: &[Read]) -> bool {
    let constant = |id| plan.constants().iter().find(|entry| entry.value() == id);
    if !matches!(constant(id).map(|entry| entry.constant().data()),
        Some(ValueData::String(text)) if text.len() <= 8)
    {
        return false;
    }
    roles.iter().all(|role| {
        let Read::Action(site) = *role else { return false };
        match plan.blocks()[site as usize].action() {
            Action::Structural {
                observation: NativeStructuralObservation::StringEqual { peer }, ..
            } => *peer == id,
            Action::LibraryCall { template, operands, .. }
                if matches!(template.primitive(), P::StringEqual | P::StringNotEqual) =>
            {
                let &[left, right] = operands.as_ref() else { return false };
                (left == id && right != id) || (right == id && constant(left).is_none())
            }
            _ => false,
        }
    })
}

pub(super) fn emit(
    body: &mut Body<'_, '_>,
    plan: &Plan,
    input: Id,
    result: Option<Id>,
    max_stack_bytes: u64,
    recursive_entries: &[Option<FuncId>],
    direct_line: Option<Value>,
) -> Result<()> {
    // The control emitters all read one immutable plan. Reuse its lazy
    // definition, reader, and control-flow inventories across the analyses.
    let facts = &plan.facts();
    let lengths = strings::checked_lengths(facts);
    let string_ranges = strings::selector_ranges(facts, &lengths);
    let mut reverse_text = reverse_text::Concats::derive(facts, &string_ranges);
    let matrix_histograms = text_rows::matrix_histograms(facts);
    // Constant folding can leave literal inputs without runtime readers.
    // Keep them in the validated plan without allocating physical lanes.
    let indexed_text_joins = (0..plan.collections().len())
        .map(|index| text_join::projection(facts, index))
        .collect::<Vec<_>>();
    let unused_constants: BTreeSet<_> = plan
        .constants()
        .iter()
        .map(|constant| constant.value())
        .filter(|&value| facts.read_roles(value).is_ok_and(|roles| {
            roles.is_empty()
                || short_text_literal_is_immediate(plan, value, roles)
                || text_join::unused_separator(plan, value, roles, &indexed_text_joins)
        }))
        .map(|value| value.get() as usize)
        .collect();
    let mut is_constant = vec![false; plan.values().len()];
    for constant in plan.constants() {
        is_constant[constant.value().get() as usize] = true;
    }
    let lanes = plan
        .values()
        .iter()
        .zip(&string_ranges)
        .enumerate()
        .map(|(index, (port, range))| {
            if unused_constants.contains(&index) || matrix_histograms[index].is_some() {
                return Ok(Lanes::Variables(Vec::new()));
            }
            shapes::validate_schema(port.definition())?;
            let width = if range.is_some() { 2 } else { width(port.definition().body())? };
            if is_constant[index] {
                return Ok(Lanes::Constant {
                    width,
                    values: Vec::new(),
                });
            }
            let kind = if port.definition().body() == &F64 { types::F64 } else { types::I64 };
            let variables = (0..width).map(|_| body.b.declare_var(kind)).collect();
            Ok(Lanes::Variables(variables))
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
        Action::LibraryCall { template, operands, output } => match template.primitive() {
            P::MapInsert => operands.get(2).copied(),
            P::MapKeyAccess => Some(*output),
            _ => None,
        },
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
    let private_rows = private_rows::Rows::derive(facts, &mut body.b);
    let mut uniform_words = vec![None; plan.iterations().len()];
    for uniform in facts.uniform_unsigned_collections() {
        if uniform.kind() == NativeScalarKind::U64 && !uniform.filtered() {
            uniform_words[uniform.iteration() as usize] = Some(uniform.word());
        }
    }
    let private_maps = map_ownership::Edits::derive(facts, &mut body.b);
    let stable_word_views = stable_word_views(facts, &private_maps, &mut body.b);
    let invariant_lanes = carriers::invariant_lanes(facts);
    let invariant_word_views = carriers::WordViews::derive(facts, &invariant_lanes, &mut body.b);
    let collection_word_views = carriers::CollectionWordViews::derive(facts, &mut body.b);
    let ascii_projections = map_projections(facts);
    let first_elements = first_elements(facts, &mut body.b, &uniform_words, &ascii_projections);
    let ascii_byte_rows = ascii_byte_rows(facts, &ascii_projections, &stable_word_views);
    let pair_indices = pair_index::Indices::derive(facts, &invariant_lanes, &mut body.b);
    let (canonical_set_builders, tagged_set_unions) = library::canonical_set_builders(facts, &pair_indices);
    let split_words = split_words::Splits::derive(facts);
    let pair_text = pair_text::derive(facts, &split_words);
    let seen_sets = seen_sets::Edits::derive(facts);
    let frontier_expansions = pair_index::expansions(facts, &pair_indices, &seen_sets);
    let layer_searches =
        layer_search::searches(facts, &canonical_set_builders, &tagged_set_unions, &frontier_expansions);
    let pair_count_filters = pair_index::count_filters(facts, &pair_indices, &seen_sets);
    let prebuilt_indexes = pair_index::prebuilt_indexes(facts, &pair_indices, &pair_text);
    let packed_indexes = pair_index::packed_indexes(
        facts, &pair_indices, &prebuilt_indexes, &frontier_expansions,
        &pair_count_filters,
    );
    let mut graphs = csr::graphs(facts);
    let degrees = csr::degree_projections(facts, &graphs);
    let csr_searches = csr::searches(facts, &graphs, &canonical_set_builders, &tagged_set_unions);
    let line_prefix = line_prefix::Searches::derive(facts);
    let mut word_views = split_words::Views::derive(facts);
    let text_ops = decimal_text::TextOps::derive(facts, &word_views);
    word_views.derive_line_suffixes(facts, &text_ops);
    let assertion_bounds = assertion_bounds::Bounds::derive(facts, &mut body.b);
    let indicators = indicator::Indicators::derive(facts);
    let borrowed_root_text = line_prefix.is_used() || maps::borrows_any_text(plan);
    if !borrowed_root_text {
        reverse_text.identify_tail_buffers(facts);
    }
    let scalar_proofs = numeric_bounds::proven_operations(plan, facts, reverse_text.positions());
    let inline_reverse_line = direct_line.and_then(|line| {
        library::single_reverse_publication(facts, &string_ranges).map(|result| (result, line))
    });
    let mut flow = Flow {
        body,
        plan,
        lanes,
        buffers: vec![None; plan.values().len()],
        result_buffers: vec![Vec::new(); plan.values().len()],
        csr_indexes: vec![None; plan.values().len()],
        rotating_buffers: vec![None; plan.values().len()],
        carriers: vec![None; plan.iterations().len()],
        private_rows,
        private_maps,
        pair_map_reads: maps::PairMapReads::derive(facts),
        pair_indices,
        prebuilt_indexes,
        packed_indexes,
        pair_text,
        seen_sets,
        frontier_expansions,
        layer_searches,
        canonical_set_builders,
        tagged_set_unions,
        pair_count_filters,
        invariant_lanes,
        invariant_word_views,
        collection_word_views,
        stable_word_views,
        singleton_cells: library::singleton_cells(facts),
        lengths: vec![false; plan.values().len()],
        first_elements,
        matrix_blocks: vec![None; plan.collections().len()],
        sum_overflow: vec![None; plan.values().len()],
        full_row_writes: vec![None; plan.collections().len()],
        row_banks: row_banks::Banks::default(),
        row_batches: vec![None; plan.collections().len()],
        text_joins: vec![None; plan.collections().len()],
        indexed_join_selections: vec![false; plan.blocks().len()],
        matrix_histograms,
        indexed_matrices: indicators.collections.clone(),
        ascii_projections,
        set_prefixes: vec![None; plan.values().len()],
        ascii_byte_rows,
        decimal_effect_words: decimal_effect_words(facts, direct_line.is_none()),
        uniform_words,
        string_ranges,
        reverse_text,
        split_words,
        word_views,
        cached_stdin_lines: None,
        assertion_bounds,
        text_ops,
        line_prefix,
        borrowed_root_text,
        inline_reverse_line,
        text_buffers: vec![None; plan.values().len()],
        root_text_rows: vec![None; plan.values().len()],
        iterations,
        blocks,
        arithmetic_error,
        scalar_proofs,
        completed,
        integrity_error,
        scratch,
        facts,
    };
    let mut word_fields = word_fields::Projections::reserve(&mut flow, max_stack_bytes);
    let suffixes = inline_suffix::Suffixes::derive(facts);
    flow.prepare(&unused_constants, &indexed_text_joins, &word_fields, &suffixes)?;
    flow.reserve_row_batches(max_stack_bytes);
    flow.reserve_pair_indices()?;
    flow.reserve_memberships()?;
    flow.reserve_private_maps()?;
    flow.reserve_private_row_buffers()?;
    flow.reserve_line_prefix_indexes()?;
    flow.reserve_word_caches(max_stack_bytes);
    flow.reserve_local_joins(max_stack_bytes, result)?;
    word_fields.fuse_split_lines(&flow);
    let elided_generator = |i| word_fields.skipped(i) || suffixes.skipped(i);
    let words_storage = lifetime::buffer_storage(
        plan,
        flow.buffers
            .iter()
            .enumerate()
            .filter_map(|(index, buffer)| {
                (buffer.is_some() && !lines(plan.values()[index].definition().body())).then_some(index)
            })
            // Owned private rows only survive until their loop is entered
            // again. Protect any result that carries their storage out.
            .chain(flow.private_rows.local_returns().iter().map(|id| id.get() as usize)),
        lifetime::BufferKind::Words,
        &flow.word_views,
    )?;
    let text_storage = lifetime::buffer_storage(
        plan,
        flow.text_buffers
            .iter()
            .zip(&flow.buffers)
            .enumerate()
            .filter_map(|(index, (text, buffer))| {
                (text.is_some() || buffer.is_some() && lines(plan.values()[index].definition().body()))
                    .then_some(index)
            }),
        lifetime::BufferKind::Text,
        &flow.word_views,
    )?;
    flow.reserve_owned_carriers(words_storage.carriers, text_storage.carriers)?;
    for result in words_storage.results {
        let lanes = lifetime::result_word_lanes(flow.schema(result).body())
            .ok_or_else(|| backend("thin return has no word lanes"))?;
        for offset in lanes {
            let zero = flow.iconst(0);
            let handle = flow.body.handle(Helper::Zeroed, &[zero])?;
            flow.result_buffers[result.get() as usize].push((offset, handle));
        }
    }
    flow.row_banks = row_banks::Banks::reserve(&mut flow, &suffixes, max_stack_bytes, result);
    csr::parse_private_graphs(flow.facts, &mut graphs, &degrees, &csr_searches, &flow.pair_text);
    let whole_graph_input = graphs.iter().flatten().any(|graph| graph.reads_text());
    let activation = plan.activation_boundary().unwrap_or(plan.entry());
    if !whole_graph_input {
        flow.cached_stdin_lines = flow.word_views.initial_stdin_lines(flow.facts, activation, input);
    }
    flow.index_small_sets(max_stack_bytes);
    let positions = scan::prepare(&flow);
    let invariant_rows = invariant_rows::reserve(&mut flow);
    let relaxations = relaxation::Schedules::reserve(&mut flow)?;
    let group = if cfg!(target_os = "macos") {
        group::prepare(&mut flow, &relaxations, direct_line.is_some())?
    } else {
        None
    };
    flow.body
        .b
        .ins()
        .jump(flow.blocks[plan.entry() as usize], &[]);
    // A bulk projection still emits its initializer, but the old loop
    // body must not retain otherwise unused imports in the executable.
    let bulk: Vec<_> = (0..plan.iterations().len())
        .map(|i| flow.bulk_row(i as u32)).collect();
    for (site, block) in plan.blocks().iter().enumerate() {
        if indicators.skipped[site] || block.iteration().is_some_and(|i| {
            elided_generator(i) || bulk[i as usize]
        }) {
            continue;
        }
        flow.body.b.switch_to_block(flow.blocks[site]);
        if let Some(group) = &group {
            group.emit(&mut flow, site as u32)?;
        }
        flow.borrow_asserted_rows(site)?;
        if let Some(iteration) = block.iteration()
            && let Loop::Tail(tail) = &plan.iterations()[iteration as usize]
            && tail.finish() as usize == site
        {
            flow.finish_reverse_append(iteration, tail)?;
        }
        if site as u32 == activation {
            let text = if let Some(output) = flow.cached_stdin_lines {
                flow.capture_cached_stdin_lines(output)?
            } else if whole_graph_input {
                // The indexed reader consumes the whole stream. Leave room
                // for multiple pipe writes before growing the input buffer.
                let capacity = flow.iconst(64 * 1024);
                let handle = flow.body.handle(Helper::StdinWithCapacity, &[capacity])?;
                flow.full_text(handle)?
            } else {
                let owner = flow.call("mech_thin_flow_stdin_span", &[flow.scratch])?;
                let failed = flow.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                flow.body.reject(failed, flow.body.failure);
                flow.body.value_slots += 1;
                let length = flow.body.b.ins().load(types::I64, MemFlags::trusted(), flow.scratch, 0);
                [owner, flow.iconst(0), length]
            };
            flow.write(input, &text)?;
        }
        if let Some(row) = &invariant_rows[site]
            && row.enter(&mut flow)?
        {
            continue;
        }
        if let Some(scan) = &positions[site] {
            scan.emit(&mut flow)?;
        }
        relaxations.emit(&mut flow, site)?;
        if let Some(broadcast) = indicators.broadcasts[site] {
            flow.emit_broadcast_indicator(broadcast)?;
            continue;
        }
        if let Some(indexed) = indicators.roots[site] {
            flow.emit_indicator(indexed)?;
            continue;
        }
        if let Some(graph) = graphs[site] {
            flow.build_csr(graph)?;
            continue;
        }
        if let Some(projection) = degrees[site] {
            flow.csr_degrees(projection)?;
            continue;
        }
        if let Action::Initialize { iteration } = block.action()
            && let Some(search) = csr_searches[*iteration as usize]
            && let Loop::Tail(tail) = &plan.iterations()[*iteration as usize]
        {
            flow.search_csr(search, tail)?;
            continue;
        }
        if let Action::Initialize { iteration } = block.action()
            && elided_generator(*iteration)
            && let Loop::Collection(cursor) = &plan.iterations()[*iteration as usize]
        {
            flow.body.b.ins().jump(flow.blocks[cursor.exit() as usize], &[]);
            continue;
        }
        if let Action::Initialize { iteration } = block.action()
            && (flow.emit_nonempty_row(*iteration)? || flow.emit_tuple_column(*iteration)?)
        {
            continue;
        }
        if word_fields.emit(&mut flow, site)? || suffixes.emit(&mut flow, site)? {
            // Projected field accesses preserve their existing terminators.
        } else if let Some((output, length)) = lengths.repeated[site] {
            flow.copy(length, output)?;
        } else if !flow.indexed_join_selections[site] {
            flow.action(
                block.action(), block.iteration(), recursive_entries.get(site).copied().flatten(),
                flow.scalar_proofs[site],
            )
                .map_err(|err| backend(format!("thin control action {site}: {err:?}")))?;
        }
        let proof = flow.scalar_proofs[site];
        if let Some((steps, target)) = numeric_bounds::literal_successor(facts, site) {
            for step in steps {
                match step {
                    numeric_bounds::ThreadStep::Constant(id, bits) => {
                        let value = flow.iconst(bits);
                        flow.write(id, &[value])?;
                    }
                    numeric_bounds::ThreadStep::Compare(index) => {
                        let scalar = &plan.blocks()[index];
                        flow.action(scalar.action(), scalar.iteration(), None, Default::default())?;
                    }
                }
            }
            flow.terminate(Term::Scalar(End::Jump(target)))?;
        } else if let Some(target) = proof.branch_target {
            flow.terminate(Term::Scalar(End::Jump(target)))?;
        } else if let Some((value, no, yes)) = proof.boolean_branch {
            let predicate = flow.word(value)?;
            flow.branch_or_select(predicate, yes, no)?;
        } else {
            flow.terminate(block.terminator())?;
        }
    }
    flow.body.b.switch_to_block(arithmetic_error);
    flow.body.b.ins().jump(flow.body.overflow, &[]);
    flow.body.b.switch_to_block(integrity_error);
    let status = flow.body.b.ins().iconst(types::I32, 3);
    flow.body.b.ins().return_(&[status]);
    flow.body.b.switch_to_block(completed);
    for output in plan.effects().iter().map(|effect| effect.value()).chain(result) {
        let decimal = flow.decimal_effect_words[output.get() as usize];
        if let Some(destination) = direct_line {
            let words = if let Some(word) = decimal {
                // Owner zero is reserved for a decimal word.
                let zero = flow.iconst(0);
                vec![zero, flow.word(word)?, zero]
            } else {
                flow.get(output)
            };
            for (index, word) in words.into_iter().enumerate() {
                flow.body.b.ins().store(MemFlags::trusted(), word, destination, 8 * index as i32);
            }
            flow.body.output_lines += 1;
            continue;
        }
        let status = if let Some(word) = decimal {
            let signed = flow.schema(word).body() == &I64;
            let word = flow.word(word)?;
            if signed {
                flow.body.output_lines += 1;
                flow.call("mech_thin_flow_stdout_i64", &[word])?
            } else {
                flow.body.raw(Helper::StdoutWord, &[word])?
            }
        } else {
            let text = flow.get(output);
            flow.body.output_lines += 1;
            flow.call("mech_thin_flow_stdout", &text)?
        };
        flow.check_status(status);
    }
    Ok(())
}

/// If the only observer reads the first word, keep that word and the
/// logical length in SSA. Only a proved infallible tuple projection may
/// stop early. Otherwise every iteration and its checks still run.
fn first_elements(
    facts: &NativeProgramFacts<'_>,
    builder: &mut cranelift_frontend::FunctionBuilder<'_>,
    uniform_words: &[Option<Id>],
    mapped_words: &[Option<Id>],
) -> Vec<Option<Variable>> {
    let plan = facts.plan();
    let mut first = vec![None; plan.values().len()];
    for collection in plan.collections() {
        let row = collection.output();
        let index = row.get() as usize;
        if collection.kind() != mech_engine::ComprehensionKind::Matrix
            || !words(plan.values()[index].definition().body())
            || collection.generators().iter().any(|&generator| {
                let index = generator as usize;
                uniform_words[index].is_some() || mapped_words[index].is_some()
            })
        {
            continue;
        }
        let Ok([Read::Action(site)]) = facts.read_roles(row) else { continue };
        let Action::LibraryCall { template, operands, .. } = plan.blocks()[*site as usize].action()
        else { continue };
        let [source, ordinal] = operands.as_ref() else { continue };
        if *source != row || template.primitive() != P::MatrixScalarAccess
            || template.output().body() != &U64
        {
            continue;
        }
        if plan.constants().iter().any(|constant| {
            constant.value() == *ordinal
                && matches!(mech_core::selector::signed_positional_ordinal(constant.constant().data()), Ok(1))
        }) {
            first[index] = Some(builder.declare_var(types::I64));
        }
    }
    first
}

/// Borrow an immutable, one-shot row after its builder completes. Restrict
/// readers to scalar access and length so the row cannot escape or be reused
/// as an update destination. Local builders can run again and keep the
/// ordinary handle-based access path.
fn stable_word_views(
    facts: &NativeProgramFacts<'_>,
    private_maps: &map_ownership::Edits,
    builder: &mut cranelift_frontend::FunctionBuilder<'_>,
) -> Vec<Option<(Variable, Variable)>> {
    let plan = facts.plan();
    let mut views = vec![None; plan.values().len()];
    let reads_cell = |row: Id| facts.read_roles(row).is_ok_and(|reads| {
        reads.iter().any(|read| {
            let Read::Action(site) = *read else { return false };
            matches!(plan.blocks()[site as usize].action(),
                Action::LibraryCall { template, operands, .. }
                if matches!(template.primitive(), P::MatrixScalarAccess | P::MapKeyAccess | P::MapContainsKey)
                    && operands.first() == Some(&row))
        })
    });
    for block in plan.blocks() {
        let Action::Structural {
            source, path, observation: NativeStructuralObservation::CanonicalValue, output,
        } = block.action() else { continue };
        let Scope::Carrier { iteration: owner } = plan.value_scopes()[source.get() as usize]
        else { continue };
        let index = output.get() as usize;
        // The current carrier owns this immutable word view until its
        // backedge. Refresh the data and extent at the projection, outside
        // any inner generator or read-only traversal that uses the field.
        let kind = plan.values()[index].definition().body();
        if block.iteration() == Some(owner)
            && matches!(path.as_ref(), [NativeStructuralStep::TupleItem { .. }])
            && (wide::is_flat_word_matrix(kind, &U64)
                || (maps::coordinate_word_map(kind) && private_maps.coordinate_read(*output).is_none()))
            && matches!(facts.definition_sites(output.get()), Ok([definition])
                if definition.role() == Producer::Structural)
            && reads_cell(*output)
        {
            views[index] = Some((builder.declare_var(types::I64), builder.declare_var(types::I64)));
        }
    }
    for block in plan.blocks() {
        let Action::LibraryCall { template, operands, .. } = block.action() else { continue };
        if !matches!(template.primitive(), P::MapKeyAccess | P::MapContainsKey) {
            continue;
        }
        let [map, _] = operands.as_ref() else { continue };
        let index = map.get() as usize;
        if views[index].is_none()
            && plan.value_scopes()[index] == (Scope::Immutable { iteration: None })
            && maps::coordinate_word_map(plan.values()[index].definition().body())
        {
            // Root definitions are published once. A later editing loop
            // copies any seed with readers outside that loop.
            views[index] = Some((builder.declare_var(types::I64), builder.declare_var(types::I64)));
        }
    }
    for constant in plan.constants() {
        let row = constant.value();
        let index = row.get() as usize;
        if !wide::is_flat_word_matrix(plan.values()[index].definition().body(), &U64) {
            continue;
        }
        if reads_cell(row) {
            views[index] = Some((builder.declare_var(types::I64), builder.declare_var(types::I64)));
        }
    }
    for collection in plan.collections() {
        let row = collection.output();
        let index = row.get() as usize;
        let kind = plan.values()[index].definition().body();
        if !(words(kind) || aggregate_buffer(kind)) || maps::pair_set_entries(kind).is_some() {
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
            if matches!(*read, Read::CollectionSource(iteration)
                if matches!(&plan.iterations()[iteration as usize], Loop::Collection(generator)
                    if matches!(generator.source(), Source::Value(source) if *source == row)))
            {
                return true;
            }
            let Read::Action(site) = *read else { return false };
            let Action::LibraryCall { template, operands, .. } = plan.blocks()[site as usize].action()
            else { return false };
            match (template.primitive(), operands.as_ref()) {
                (P::SequenceLength, [input]) => *input == row,
                (P::MatrixToMapConversion, [input]) if *input == row =>
                    maps::coordinate_word_entries(kind, template.output().body()),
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
fn map_projections(facts: &NativeProgramFacts<'_>) -> Vec<Option<Id>> {
    let plan = facts.plan();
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
            || maps::payload(schema(map).body()).is_some()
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
    facts: &NativeProgramFacts<'_>,
    maps: &[Option<Id>],
    views: &[Option<(Variable, Variable)>],
) -> Vec<bool> {
    let plan = facts.plan();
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
        let row = plan.collections()[generator.collection() as usize].output();
        let output = row.get() as usize;
        // Compact ASCII storage serves only scalar reads and length. Sequence
        // generators need a backing word row even when scalar readers borrow it.
        if views[output].is_none()
            || !facts.read_roles(row).is_ok_and(|reads| reads.iter().all(|read| {
                matches!(read, Read::Action(site)
                    if matches!(plan.blocks()[*site as usize].action(), Action::LibraryCall { template, .. }
                        if matches!(template.primitive(), P::MatrixScalarAccess | P::SequenceLength)))
            }))
        {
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
fn decimal_effect_words(facts: &NativeProgramFacts<'_>, signed: bool) -> Vec<Option<Id>> {
    let plan = facts.plan();
    let mut words = vec![None; plan.values().len()];
    for block in plan.blocks() {
        let Action::LibraryCall { template, operands, output } = block.action() else { continue };
        let [input] = operands.as_ref() else { continue };
        if block.iteration().is_some()
            || template.primitive() != P::ScalarTextConversion
            || !(template.inputs()[0].body() == &U64 || (signed && template.inputs()[0].body() == &I64))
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
        if self.schema(value).body() == &F64 {
            let lane = self.scalar_lane(value).expect("one validated F64 lane");
            return vec![self.body.b.ins().bitcast(types::I64, MemFlags::new(), lane)];
        }
        match &self.lanes[value.get() as usize] {
            Lanes::Variables(variables) => variables
                .iter()
                .map(|&var| self.body.b.use_var(var))
                .collect(),
            Lanes::Constant { values, .. } => values.clone(),
        }
    }

    fn scalar_lane(&mut self, value: Id) -> Result<Value> {
        match &self.lanes[value.get() as usize] {
            Lanes::Variables(variables) if let [variable] = variables.as_slice() => {
                Ok(self.body.b.use_var(*variable))
            }
            Lanes::Constant { values, .. } if let [value] = values.as_slice() => Ok(*value),
            _ => Err(backend("expected one thin control lane")),
        }
    }

    fn word(&mut self, value: Id) -> Result<Value> {
        let lane = self.scalar_lane(value)?;
        if self.schema(value).body() == &F64 {
            Ok(self.body.b.ins().bitcast(types::I64, MemFlags::new(), lane))
        } else {
            Ok(lane)
        }
    }

    fn write(&mut self, id: Id, lanes: &[Value]) -> Result<()> {
        let vars = self.lanes[id.get() as usize].variables()?;
        if vars.len() != lanes.len() {
            return Err(backend("thin control lane shape differs"));
        }
        let float = self.schema(id).body() == &F64;
        for (&var, &lane) in vars.iter().zip(lanes) {
            let lane = if float && self.body.b.func.dfg.value_type(lane) == types::I64 {
                self.body.b.ins().bitcast(types::F64, MemFlags::new(), lane)
            } else {
                lane
            };
            self.body.b.def_var(var, lane);
        }
        let index = id.get() as usize;
        if let Some((pointer, length)) = self.stable_word_views[index]
            && self.plan.value_scopes()[index] == (Scope::Immutable { iteration: None })
            && maps::coordinate_word_map(self.schema(id).body())
        {
            let data = self.body.handle(Helper::Data, lanes)?;
            let count = self.body.raw(Helper::Length, lanes)?;
            self.body.b.def_var(pointer, data);
            self.body.b.def_var(length, count);
        }
        Ok(())
    }

    fn copy(&mut self, from: Id, to: Id) -> Result<()> {
        shapes::validate_move(self.schema(from).body(), self.schema(to).body())?;
        if self.schema(from).body() == &F64 && self.schema(to).body() == &F64 {
            let value = self.scalar_lane(from)?;
            return self.write(to, &[value]);
        }
        let mut lanes = self.get(from);
        for (offset, target) in self.result_buffers[to.get() as usize].clone() {
            let status = self.call("mech_thin_flow_copy_words", &[target, lanes[offset]])?;
            self.check_status(status);
            lanes[offset] = target;
        }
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
            (S::String, ValueData::String(text)) if text.is_empty() => {
                // Empty constant strings borrow a static span like other
                // immutable text. No value slot is needed for the literal.
                let data = self.body.static_data(vec![0], 1)?;
                Ok(vec![self.iconst(u64::MAX), data, self.iconst(0)])
            }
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
            (kind, ValueData::Matrix(matrix)) if matrix::is_text_vector(kind) => {
                let mech_core::snapshot::SequenceView::String(cells) = matrix.elements() else {
                    return Err(backend("invalid thin text row constant"));
                };
                let handle = self.reserve_text_row()?;
                self.clear_text_row(handle)?;
                for cell in cells {
                    let text = self.body.step(&Step::LiteralText(cell.clone()))?;
                    let args = [handle, text, self.iconst(0), self.iconst(cell.len() as u64)];
                    let status = self.call("mech_thin_text_row_push", &args)?;
                    self.check_status(status);
                }
                Ok(vec![handle, self.iconst(text_rows::MATERIALIZED), self.iconst(cells.len() as u64)])
            }
            (kind, ValueData::Matrix(matrix)) if self::matrix::is_word_matrix(kind) && !words(kind) => {
                use mech_core::snapshot::SequenceView;
                let S::Matrix { dimensions, .. } = kind else { unreachable!() };
                let [D::Constant(rows), D::Constant(columns)] = dimensions.as_ref() else {
                    return Err(backend("thin dense matrix literal requires closed dimensions"));
                };
                let values = matrix.elements();
                let value_bits = |index: usize| match values {
                    SequenceView::Bool(values) => Some(u64::from(values[index])),
                    SequenceView::U8(values) => Some(u64::from(values[index])),
                    SequenceView::U16(values) => Some(u64::from(values[index])),
                    SequenceView::U32(values) => Some(u64::from(values[index])),
                    SequenceView::U64(values) | SequenceView::Index(values) => Some(values[index]),
                    SequenceView::I64(values) => Some(values[index] as u64),
                    SequenceView::F64(values) => Some(values[index].bits()),
                    _ => None,
                };
                let (rows, columns) = (*rows as usize, *columns as usize);
                if rows.checked_mul(columns) != Some(values.len()) {
                    return Err(backend("thin dense matrix literal has inconsistent dimensions"));
                }
                let args = [self.iconst(rows as u64), self.iconst(columns as u64)];
                let handle = self.new_matrix_value("mech_thin_matrix_zeroed", &args)?;
                if !values.is_empty() {
                    let mut bytes = Vec::with_capacity(values.len() * size_of::<u64>());
                    for column in 0..columns {
                        for row in 0..rows {
                            let bits = value_bits(row * columns + column)
                                .ok_or_else(|| backend("invalid thin dense matrix literal"))?;
                            bytes.extend_from_slice(&bits.to_ne_bytes());
                        }
                    }
                    let byte_count = bytes.len() as u64;
                    let source = self.body.static_data(bytes, 8)?;
                    let destination = self.body.handle(Helper::DataMut, &[handle])?;
                    self.body.b.emit_small_memory_copy(
                        self.body.module.target_config(),
                        destination, source, byte_count, 8, 8, true, MemFlags::new(),
                    );
                }
                Ok(vec![handle])
            }
            (kind, ValueData::Matrix(matrix))
                if aggregate_buffer(kind) && matrix.elements().is_empty() =>
            {
                // An empty aggregate row has no payload lanes to materialize.
                let zero = self.iconst(0);
                Ok(vec![self.body.handle(Helper::Zeroed, &[zero])?])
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
                        SequenceView::I64(words) => words.iter()
                            .flat_map(|word| word.to_ne_bytes()).collect(),
                        SequenceView::F64(words) => words.iter()
                            .flat_map(|word| word.bits().to_ne_bytes()).collect(),
                        SequenceView::Bool(words) => words.iter()
                            .flat_map(|&word| u64::from(word).to_ne_bytes()).collect(),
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
            (kind, ValueData::Set(set)) if row_set(kind) => {
                use mech_core::snapshot::SequenceView;
                let mut words = Vec::new();
                let count = set.elements().len();
                if count != 0 {
                    let mut expected_width = None;
                    for row in set.elements() {
                        let (tag, key) = match row.data() {
                            ValueData::Tuple(items) => {
                                let [ValueData::U64(tag), key] = items.as_ref() else {
                                    return Err(backend("invalid thin tagged row key"));
                                };
                                (Some(*tag), key)
                            }
                            key => (None, key),
                        };
                        let ValueData::Matrix(row) = key else {
                            return Err(backend("invalid thin row set constant"));
                        };
                        let SequenceView::U64(cells) = row.elements() else {
                            return Err(backend("invalid thin U64 row key"));
                        };
                        if let Some(width) = expected_width {
                            if width != cells.len() {
                                return Err(backend("thin constant row set requires uniform widths"));
                            }
                        } else {
                            expected_width = Some(cells.len());
                            words.extend([cells.len() as u64 + u64::from(tag.is_some()), count as u64]);
                        }
                        words.extend(tag);
                        words.extend_from_slice(cells);
                    }
                }
                let count = self.iconst(words.len() as u64);
                let handle = self.body.handle(Helper::Zeroed, &[count])?;
                let data = self.body.handle(Helper::DataMut, &[handle])?;
                for (index, word) in words.into_iter().enumerate() {
                    let offset = index.checked_mul(size_of::<u64>())
                        .and_then(|offset| i32::try_from(offset).ok())
                        .ok_or_else(|| backend("thin row set constant is too large"))?;
                    let word = self.iconst(word);
                    self.body.b.ins().store(MemFlags::new(), word, data, offset);
                }
                Ok(vec![handle])
            }
            (kind, ValueData::Set(set)) if pair_set(kind) => {
                let S::Set { element, .. } = kind else { unreachable!() };
                let count = set.elements().len().checked_mul(2)
                    .ok_or_else(|| backend("thin pair set constant is too large"))?;
                let count = self.iconst(count as u64);
                let handle = self.body.handle(Helper::Zeroed, &[count])?;
                let data = self.body.handle(Helper::DataMut, &[handle])?;
                for (index, label) in set.elements().iter().enumerate() {
                    let lanes = self.constant_lanes(element, label.data())?;
                    let offset = index.checked_mul(2 * size_of::<u64>())
                        .and_then(|offset| i32::try_from(offset).ok())
                        .ok_or_else(|| backend("thin pair set constant is too large"))?;
                    self.body.b.ins().store(MemFlags::new(), lanes[0], data, offset);
                    let next = offset.checked_add(size_of::<u64>() as i32)
                        .ok_or_else(|| backend("thin pair set constant is too large"))?;
                    self.body.b.ins().store(MemFlags::new(), lanes[1], data, next);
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
                ValueData::Index(value) | ValueData::Id(value) => *value as u64,
                ValueData::F64(value) => value.bits(),
                _ => return Err(backend("unsupported constant in thin control")),
            })]),
        }
    }

    fn prepare(
        &mut self,
        unused_constants: &BTreeSet<usize>,
        indexed_text_joins: &[Option<text_join::Projection>],
        fields: &word_fields::Projections,
        suffixes: &inline_suffix::Suffixes,
    ) -> Result<()> {
        let plan = self.plan;
        let facts = self.facts;
        for constant in plan.constants() {
            let index = constant.value().get() as usize;
            if unused_constants.contains(&index) {
                continue;
            }
            let kind = plan.values()[index].definition().body();
            let data = constant.constant().data();
            if let Some((pointer, length)) = self.stable_word_views[index]
                && let ValueData::Matrix(matrix) = data
                && let mech_core::snapshot::SequenceView::U64(words) = matrix.elements()
            {
                let bytes = words.iter().flat_map(|word| word.to_ne_bytes()).collect();
                let address = self.body.static_data(bytes, core::mem::align_of::<u64>() as u64)?;
                let count = self.iconst(words.len() as u64);
                self.body.b.def_var(pointer, address);
                self.body.b.def_var(length, count);
            }
            let mut lanes = self.constant_lanes(kind, data)?;
            let Lanes::Constant { width, values } = &mut self.lanes[index] else {
                return Err(backend("thin constant has no entry lanes"));
            };
            if *width != lanes.len() {
                return Err(backend("thin control lane shape differs"));
            }
            if kind == &F64 {
                lanes[0] = self.body.b.ins().bitcast(types::F64, MemFlags::new(), lanes[0]);
            }
            // Entry constants dominate the whole control graph. Using their
            // values directly avoids creating and then eliminating block parameters.
            *values = lanes;
        }
        for (collection_id, collection) in self.plan.collections().iter().enumerate() {
            let index = collection_id;
            let begin = collection.begin() as usize;
            if self.indexed_matrices[index] || fields.omits(begin) || suffixes.omits(begin) {
                continue;
            }
            if matches!(collection.kind(), mech_engine::ComprehensionKind::MatrixHorizontalBlocks { .. }) {
                self.reserve_matrix_blocks(index, collection)?;
                continue;
            }
            if let NativeCollectionResult::Histogram(sink) = collection.result() {
                self.reserve_buffer(sink.output())?;
                continue;
            }
            if matches!(collection.result(), NativeCollectionResult::TextJoin(_)) {
                let scratch = if collection.parent().is_some() {
                    text_join::copied_before_reuse(facts, index)
                        .ok_or_else(|| backend("thin nested text join requires a consuming collection push"))?;
                    Some(self.reserve_text_buffer()?)
                } else {
                    None
                };
                let buffer = self.body.b.declare_var(types::I64);
                let has_items = self.body.b.declare_var(types::I64);
                let indexed = indexed_text_joins[index].map(|projection| {
                    self.indexed_join_selections[projection.selection as usize] = true;
                    text_join::Indexed::new(&mut self.body.b, projection)
                });
                self.text_joins[index] = Some(text_join::Join { buffer, has_items, indexed, scratch });
                continue;
            }
            let output = collection.output();
            let kind = self.schema(output).body();
            let set = collection.kind() == mech_engine::ComprehensionKind::Set;
            let supported = match collection.kind() {
                mech_engine::ComprehensionKind::Set => {
                    set_buffer(kind) && word_set_cardinality(self.schema(output)).is_ok()
                }
                mech_engine::ComprehensionKind::Matrix
                | mech_engine::ComprehensionKind::MatrixPreserveShape => {
                    buffered(kind) || lines(kind)
                }
                _ => false,
            };
            if !matches!(collection.result(), NativeCollectionResult::Materialized) || !supported {
                return Err(backend("thin control requires a materialized word collection"));
            }
            if self.pair_indices.discarded(output) || self.pair_text.discards(output) {
                continue;
            }
            let index = output.get() as usize;
            if !set && !lines(kind) && super::super::lower::only_length_is_used(self.plan, output) {
                self.lengths[index] = true;
            } else if collection.kind() == mech_engine::ComprehensionKind::Matrix
                && matches!(kind, S::Matrix { element, .. } if matches!(element.as_ref(), &I64 | &U64))
                && let [generator] = collection.generators()
                && self.direct_row_source(*generator)
                && let Ok([Read::Action(site)]) = facts.read_roles(output)
                && let Action::LibraryCall { template, operands, .. } = plan.blocks()[*site as usize].action()
                && template.primitive() == P::Sum
                && operands.as_ref() == [output]
                && wide::is_flat_word_matrix(kind, template.output().body())
            {
                // Defer the overflow error to the actual sum. A failure in
                // a later element of the comprehension must still win.
                self.sum_overflow[index] = Some(self.body.b.declare_var(types::I8));
            } else if self.first_elements[index].is_none()
                && !matches!(self.canonical_set_builder(collection.generators()),
                    Some(library::CanonicalSetBuilder::Copy { reuse_buffer: true, .. }
                       | library::CanonicalSetBuilder::TaggedUnion))
            {
                if collection.parent().is_none()
                    && lines(self.schema(output).body())
                    && !self.pair_text.prebuilds(output)
                {
                    self.root_text_rows[index] = Some(self.body.b.declare_var(types::I64));
                } else {
                    self.reserve_buffer(output)?;
                    let kind = self.schema(output).body();
                    if collection.kind() == mech_engine::ComprehensionKind::Matrix
                        && let [generator] = collection.generators()
                        && self.uniform_words[*generator as usize].is_none()
                        // A single push can contain a variable number of words.
                        // Keep the entry builder that writes the set length and
                        // its members before converting the row to a map.
                        && maps::pair_set_entries(kind).is_none()
                        && let Loop::Collection(cursor) = &plan.iterations()[*generator as usize]
                        && ((matches!(cursor.source(), Source::U64Range(_))
                                && wide::is_word_row(kind, &U64))
                            || (self.direct_row_source(*generator) && (words(kind) || aggregate_buffer(kind))))
                        && plan.blocks()[collection.push() as usize].iteration() == Some(*generator)
                        && facts.strictly_dominates(collection.push(), cursor.latch()) == Ok(true)
                    {
                        // One push on every generator visit gives an exact output
                        // size. The builder owns the buffer until it finishes.
                        let pointer = self.body.b.declare_var(types::I64);
                        self.full_row_writes[collection_id] = Some(pointer);
                    }
                }
            }
        }
        for (site, block) in self.plan.blocks().iter().enumerate() {
            if fields.omits(site) || suffixes.omits(site) { continue; }
            if let Action::LibraryCall {
                template, operands, output,
            } = block.action() {
                if self.singleton_cells[output.get() as usize].is_some()
                    || self.matrix_histograms[output.get() as usize].is_some()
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
                } else if (set_buffer(template.output().body())
                    && matches!(
                        template.primitive(),
                        P::MatrixToSetConversion
                            | P::SetUnion
                            | P::SetDifference
                            | P::SetIntersection
                            | P::SetPack(_)
                    )) || matches!(
                    template.primitive(),
                    P::SequenceValueSortIndices
                ) || (matches!(template.primitive(), P::MatrixRangeAccess | P::MatrixColumns)
                    && !matrix::is_float_matrix(template.output().body()))
                    || (self.string_ranges[output.get() as usize].is_none()
                    && library::materializes_word_range(template))
                    || library::word_vector_concat(template)
                    || wide::is_widening_conversion(template)
                    || text_rows::row_producer(template.primitive(), template.output().body())
                    || (text_rows::optional_number(template.primitive())
                        && aggregate_buffer(template.output().body()))
                    || (maps::payload(template.output().body()).is_some()
                        && matches!(template.primitive(), P::MapNew | P::MapInsert | P::StringHistogram | P::MatrixToMapConversion)
                        && !self.private_maps.updates(*output))
                    || (maps::coordinate_map(template.output().body())
                        && matches!(template.primitive(), P::MatrixToMapConversion | P::MapReplace)
                        && !self.private_maps.updates(*output))
                    || (template.primitive() == P::MapKeyAccess
                        && maps::pair_map_set_lanes(template.inputs()[0].body()).is_some())
                    || (private_rows::is_replace(template)
                        && !self.private_rows.has_update(operands[0], *output)
                        && !self.private_rows.root_update(*output))
                {
                    self.reserve_buffer(*output)?;
                }
            }
        }
        for collection in plan.collections() {
            if let Some(library::CanonicalSetBuilder::Copy { source, reuse_buffer: true }) =
                self.canonical_set_builder(collection.generators())
            {
                // The destination is still a local buffer owner in the
                // native lifetime analysis, with the same scope as its source.
                self.buffers[collection.output().get() as usize] = Some(self.buffer(source)?);
            }
        }
        for iteration in plan.iterations() {
            if let Loop::Collection(generator) = iteration
                && let Source::Value(source) = generator.source()
                && row_set(self.schema(*source).body())
                && let Some(element) = generator.element()
            {
                self.reserve_row_key(element)?;
            }
        }
        for block in plan.blocks() {
            if let Action::Structural {
                output, observation: NativeStructuralObservation::SequenceElement { .. }, ..
            } = block.action()
                && row_key(self.schema(*output).body())
            {
                self.reserve_row_key(*output)?;
            }
        }
        for output in strings::reusable_text_outputs(plan, &self.string_ranges, &self.reverse_text) {
            if self.decimal_effect_words[output.get() as usize].is_none()
                && !self.split_words.elides(output)
                && !self.reverse_text.owns_output(output)
                && self.word_views.view(output).is_none()
                && !self.word_views.replaces(output)
                && !self.line_prefix.elides(output)
            {
                self.text_buffers[output.get() as usize] = Some(self.reserve_text_buffer()?);
            }
        }
        Ok(())
    }

    fn deduplicate_set(&mut self, output: Id, handle: Value) -> Result<()> {
        let helper = if row_set(self.schema(output).body()) {
            "mech_thin_flow_finish_row_set"
        } else if pair_set(self.schema(output).body()) {
            "mech_thin_flow_deduplicate_pairs"
        } else {
            "mech_thin_flow_deduplicate_words"
        };
        let status = self.call(helper, &[handle])?;
        self.check_status(status);
        Ok(())
    }

    fn reserve_row_key(&mut self, output: Id) -> Result<()> {
        let zero = self.iconst(0);
        let handle = self.body.handle(Helper::Zeroed, &[zero])?;
        self.buffers[output.get() as usize] = Some(handle);
        Ok(())
    }

    fn row_key_arguments(&mut self, set: Value, element: Id) -> Result<[Value; 4]> {
        match self.get(element).as_slice() {
            [row] => Ok([set, *row, self.iconst(0), self.iconst(0)]),
            [tag, row] => Ok([set, *row, *tag, self.iconst(1)]),
            _ => Err(backend("unsupported thin row key")),
        }
    }

    fn read_row_key(&mut self, set: Value, index: Value, output: Id) -> Result<()> {
        let target = self.buffer(output)?;
        let tagged = matches!(self.schema(output).body(), S::Tuple(_));
        let prefix = if tagged { self.scratch } else { self.iconst(0) };
        let status = self.call("mech_thin_flow_read_row_key", &[target, set, index, prefix])?;
        self.check_status(status);
        if tagged {
            let tag = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0);
            self.write(output, &[tag, target])
        } else {
            self.write(output, &[target])
        }
    }

    fn row_set_length(&mut self, handle: Value) -> Result<Value> {
        let length = self.call("mech_thin_flow_row_set_len", &[handle])?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, length, -1);
        self.body.reject(invalid, self.body.failure);
        Ok(length)
    }

    fn reserve_text_buffer(&mut self) -> Result<Value> {
        let owner = self.call("mech_thin_flow_empty_text", &[])?;
        let missing = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
        self.body.reject(missing, self.body.failure);
        self.body.value_slots += 1;
        Ok(owner)
    }

    fn reserve_buffer(&mut self, output: Id) -> Result<()> {
        if matrix::is_text_vector(self.schema(output).body()) {
            let handle = self.reserve_text_row()?;
            self.buffers[output.get() as usize] = Some(handle);
            return Ok(());
        }
        if !flat_buffer(self.schema(output).body()) {
            return Err(backend("thin result requires a word buffer"));
        }
        let zero = self.iconst(0);
        let handle = self.body.handle(Helper::Zeroed, &[zero])?;
        self.buffers[output.get() as usize] = Some(handle);
        Ok(())
    }

    fn buffer(&mut self, output: Id) -> Result<Value> {
        let index = output.get() as usize;
        if let Some(row) = self.root_text_rows[index] {
            return Ok(self.body.b.use_var(row));
        }
        if let Some(buffer) = self.rotating_buffers[index] {
            let phase = self.body.b.use_var(buffer.phase);
            return Ok(self.body.b.ins().select(phase, buffer.banks[0], buffer.banks[1]));
        }
        self.buffers[index].ok_or_else(|| backend("missing thin collection buffer"))
    }

    fn action(
        &mut self,
        action: &Action,
        iteration: Option<u32>,
        recursive_entry: Option<FuncId>,
        proof: numeric_bounds::Proof,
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
                use NativeScalarOp::*;
                if let Some(word) = proof.population_count {
                    let word = self.word(word)?;
                    let count = self.body.b.ins().popcnt(word);
                    return self.write(*output, &[count]);
                }
                let native_float = match (*op, operands.as_ref()) {
                    (U64ToF64 | I64ToF64, &[input]) => {
                        let input = self.scalar_lane(input)?;
                        Some(if *op == U64ToF64 {
                            self.body.b.ins().fcvt_from_uint(types::F64, input)
                        } else {
                            self.body.b.ins().fcvt_from_sint(types::F64, input)
                        })
                    }
                    (F64Add | F64Sub | F64Mul | F64Div, &[left, right]) => {
                        let left = self.scalar_lane(left)?;
                        let right = self.scalar_lane(right)?;
                        Some(f64_arithmetic(&mut self.body.b, *op, left, right))
                    }
                    (F64Neg | F64Sqrt, &[input]) => {
                        let input = self.scalar_lane(input)?;
                        Some(f64_unary(&mut self.body.b, *op, input))
                    }
                    (F64ToU64, &[input]) if proof.arithmetic => {
                        let input = self.scalar_lane(input)?;
                        Some(self.body.b.ins().fcvt_to_uint_sat(types::I64, input))
                    }
                    _ => None,
                };
                if let Some(out) = native_float {
                    return self.write(*output, &[out]);
                }
                let mut scalar_op = *op;
                let mut words = operands.iter().enumerate()
                    .map(|(index, &id)| match proof.boolean_operands.get(index).copied().flatten() {
                        Some(truth) => Ok(self.iconst(u64::from(truth))),
                        None => self.word(id),
                    })
                    .collect::<Result<Vec<_>>>()?;
                if !proof.arithmetic && matches!(scalar_op, NativeScalarOp::I64Mul | NativeScalarOp::U64Mul)
                    && let &[left, right] = operands.as_ref()
                {
                    let twice = match (self.constant(left), self.constant(right)) {
                        (Some(ValueData::I64(2) | ValueData::U64(2)), _) => Some(words[1]),
                        (_, Some(ValueData::I64(2) | ValueData::U64(2))) => Some(words[0]),
                        _ => None,
                    };
                    if let Some(value) = twice {
                        if scalar_op == NativeScalarOp::I64Mul {
                            let doubled = numeric_bounds::checked_signed_double(
                                &mut self.body.b, value, self.arithmetic_error,
                            );
                            return self.write(*output, &[doubled]);
                        }
                        scalar_op = NativeScalarOp::U64Add;
                        words.copy_from_slice(&[value, value]);
                    }
                }
                let immediate = match (scalar_op, operands.as_ref()) {
                    (NativeScalarOp::I64Add, &[left, right]) => {
                        match (self.constant(left), self.constant(right)) {
                            (Some(ValueData::I64(addend)), _) => Some((words[1], *addend)),
                            (_, Some(ValueData::I64(addend))) => Some((words[0], *addend)),
                            _ => None,
                        }
                    }
                    (NativeScalarOp::I64Sub, &[_, right]) => match self.constant(right) {
                        Some(ValueData::I64(subtrahend)) => Some((words[0], *subtrahend)),
                        _ => None,
                    },
                    _ => None,
                };
                let out = if proof.arithmetic {
                    let b = &mut self.body.b;
                    match scalar_op {
                        U64Add | I64Add => b.ins().iadd(words[0], words[1]),
                        U64Sub | I64Sub => b.ins().isub(words[0], words[1]),
                        U64Mul | I64Mul => b.ins().imul(words[0], words[1]),
                        U64Div => b.ins().udiv(words[0], words[1]),
                        U64Rem => b.ins().urem(words[0], words[1]),
                        _ => unreachable!("proved thin scalar operation"),
                    }
                } else if let Some((input, constant)) = immediate {
                    numeric_bounds::checked_signed_offset(
                        &mut self.body.b, input, constant,
                        scalar_op == NativeScalarOp::I64Sub, self.arithmetic_error,
                    )
                } else {
                    primitive(&mut self.body.b, scalar_op, &words, self.arithmetic_error)
                };
                self.write(*output, &[out])
            }
            Action::LibraryCall {
                template,
                operands,
                output,
            } => self.library(template, operands, *output, iteration),
            Action::RecursiveCall { .. } => return Err(backend("typed recursion requires the compact heap ABI")),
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
                if matches!(
                    observation,
                    NativeStructuralObservation::SequenceLength { .. }
                        | NativeStructuralObservation::SequenceElement { .. }
                ) {
                    let element = match field {
                        S::Matrix { element, .. } if flat_buffer(field) => element,
                        S::Set { element, .. } if set_buffer(field) => element,
                        _ => return Err(backend("thin collection pattern requires flat storage")),
                    };
                    let handle = self.get(*source)[offset];
                    let lanes = i64::try_from(width(element)?)
                        .map_err(|_| backend("thin array pattern element width overflows"))?;
                    let count = if row_set(field) {
                        self.row_set_length(handle)?
                    } else {
                        let words = self.body.raw(Helper::Length, &[handle])?;
                        self.body.b.ins().udiv_imm(words, lanes)
                    };
                    if let NativeStructuralObservation::SequenceLength { length } = observation {
                        let equal = self.body.b.ins().icmp_imm(IntCC::Equal, count, i64::from(*length));
                        let equal = self.body.b.ins().uextend(types::I64, equal);
                        return self.write(*output, &[equal]);
                    }
                    let NativeStructuralObservation::SequenceElement { ordinal } = observation else {
                        unreachable!()
                    };
                    let out_of_range = self.body.b.ins().icmp_imm(
                        IntCC::UnsignedLessThanOrEqual, count, i64::from(*ordinal),
                    );
                    self.body.reject(out_of_range, self.body.failure);
                    let position = self.iconst(u64::from(*ordinal));
                    if row_set(field) {
                        return self.read_row_key(handle, position, *output);
                    }
                    let pointer = self.body.handle(Helper::Data, &[handle])?;
                    let words = self.load_buffer_element(pointer, position, lanes);
                    return self.write(*output, &words);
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
                    let equal = self.equal_text_to(&source[offset..offset + 3], *peer)?;
                    return self.write(*output, &[equal]);
                }
                if !matches!(
                    observation,
                    NativeStructuralObservation::CanonicalValue | NativeStructuralObservation::U64
                ) || width(field)? != self.lanes[output.get() as usize].variables()?.len()
                {
                    return Err(backend("unsupported thin structural observation"));
                }
                shapes::validate_move(field, self.schema(*output).body())?;
                let result = self.get(*source);
                if let Some((pointer, length)) = self.stable_word_views[output.get() as usize] {
                    let (data, count) = if let Some(view) = self.private_row(*output) {
                        view
                    } else {
                        let handle = result[offset];
                        let data = self.body.handle(Helper::Data, &[handle])?;
                        let count = self.body.raw(Helper::Length, &[handle])?;
                        (data, count)
                    };
                    self.body.b.def_var(pointer, data);
                    self.body.b.def_var(length, count);
                }
                self.write(
                    *output,
                    &result[offset..offset + width(self.schema(*output).body())?],
                )
            }
            Action::CollectionBegin { collection } => {
                if let Some(join) = self.text_joins[*collection as usize] {
                    let buffer = if join.indexed.is_some_and(|i| i.has_local_buffer()) {
                        // The range initializer selects a private slot or an owned string.
                        self.iconst(0)
                    } else if let Some(scratch) = join.scratch {
                        let status = self.call("mech_thin_flow_clear_text", &[scratch])?;
                        self.check_status(status);
                        scratch
                    } else {
                        self.reserve_text_buffer()?
                    };
                    self.body.b.def_var(join.buffer, buffer);
                    let zero = self.iconst(0);
                    if let Some(indexed) = join.indexed {
                        indexed.reset(&mut self.body.b, zero);
                    } else {
                        self.body.b.def_var(join.has_items, zero);
                    }
                    return Ok(());
                }
                if let Some(known) = self.matrix_blocks[*collection as usize] {
                    return self.start_matrix_blocks(*collection, known);
                }
                if self.full_row_writes[*collection as usize].is_some() {
                    // Initialization resizes the private row to its exact
                    // length. Every surviving cell is overwritten before use.
                    return Ok(());
                }
                let batch = self.row_batches[*collection as usize];
                let collection = &self.plan.collections()[*collection as usize];
                if let NativeCollectionResult::Histogram(sink) = collection.result() {
                    let target = self.buffer(sink.output())?;
                    let status = self.call("mech_thin_flow_string_map_clear", &[target])?;
                    self.check_status(status);
                    return Ok(());
                }
                let output = collection.output();
                if self.pair_indices.discarded(output) || self.pair_text.discards(output)
                    || self.pair_text.prebuilds(output)
                    || self.filters_pair_counts(collection.generators())
                    || self.builds_canonical_set(collection.generators())
                {
                    return Ok(());
                }
                let zero = self.iconst(0);
                let index = output.get() as usize;
                if let Some(first) = self.first_elements[index] {
                    self.body.b.def_var(first, zero);
                    return self.write(output, &[zero]);
                }
                if let Some(overflow) = self.sum_overflow[index] {
                    let clear = self.body.b.ins().iconst(types::I8, 0);
                    self.body.b.def_var(overflow, clear);
                    return self.write(output, &[zero]);
                }
                if self.lengths[index] {
                    return self.write(output, &[zero]);
                }
                if let Some(row) = self.root_text_rows[index] {
                    if self.word_views.borrows_tails(output) { return Ok(()); }
                    let handle = self.reserve_text_row()?;
                    self.body.b.def_var(row, handle);
                    return Ok(());
                }
                if let Some(batch) = batch {
                    self.body.b.def_var(batch.used, zero);
                }
                let handle = self.buffer(output)?;
                if lines(self.schema(output).body()) {
                    return self.clear_text_row(handle);
                }
                let status = self.body.raw(Helper::Truncate, &[handle, zero])?;
                self.check_status(status);
                Ok(())
            }
            Action::CollectionPush { collection, value } => {
                let collection_id = *collection as usize;
                if let Some(known) = self.matrix_blocks[collection_id] {
                    return self.append_matrix_block(*collection, known, *value);
                }
                let index = collection_id;
                let collection = &self.plan.collections()[index];
                if let NativeCollectionResult::TextJoin(sink) = collection.result() {
                    let join = self.text_joins[index]
                        .ok_or_else(|| backend("thin text join has no buffer"))?;
                    let buffer = self.body.b.use_var(join.buffer);
                    if let Some(indexed) = join.indexed {
                        return self.append_indexed_join(buffer, indexed);
                    }
                    let mut operands = vec![buffer];
                    operands.extend(self.get(*value));
                    operands.extend(self.get(sink.separator()));
                    operands.push(self.body.b.use_var(join.has_items));
                    let status = self.call("mech_thin_flow_text_join_push", &operands)?;
                    self.check_status(status);
                    let one = self.iconst(1);
                    self.body.b.def_var(join.has_items, one);
                    return Ok(());
                }
                if let NativeCollectionResult::Histogram(sink) = collection.result() {
                    let mut operands = vec![self.buffer(sink.output())?];
                    operands.extend(self.get(*value));
                    let status = self.call("mech_thin_flow_string_histogram_push", &operands)?;
                    self.check_status(status);
                    return Ok(());
                }
                let output = collection.output();
                if self.pair_indices.discarded(output) || self.pair_text.discards(output)
                    || self.builds_canonical_set(collection.generators())
                {
                    return Ok(());
                }
                let index = output.get() as usize;
                if let Some(overflow) = self.sum_overflow[index] {
                    let sum = self.word(output)?;
                    let word = self.word(*value)?;
                    let (next, bad) = if self.schema(*value).body() == &I64 {
                        self.body.b.ins().sadd_overflow(sum, word)
                    } else {
                        self.body.b.ins().uadd_overflow(sum, word)
                    };
                    let prior = self.body.b.use_var(overflow);
                    let failed = self.body.b.ins().bor(prior, bad);
                    self.body.b.def_var(overflow, failed);
                    return self.write(output, &[next]);
                }
                if let Some(pointer) = self.full_row_writes[collection_id] {
                    let generator = collection.generators()[0] as usize;
                    let position = self.body.b.use_var(self.iterations[generator].cursor);
                    let base = self.body.b.use_var(pointer);
                    let lanes = self.get(*value);
                    if lanes.len() != self.buffer_lanes(output)? as usize {
                        return Err(backend("thin collection element lane count differs"));
                    }
                    let stride = i32::try_from(lanes.len() * size_of::<u64>())
                        .map_err(|_| backend("thin row stride exceeds the address range"))?;
                    let offset = self.body.b.ins().imul_imm(position, i64::from(stride));
                    let address = self.body.b.ins().iadd(base, offset);
                    for (lane, word) in lanes.into_iter().enumerate() {
                        let offset = (lane * size_of::<u64>()) as i32;
                        self.body.b.ins().store(MemFlags::new(), word, address, offset);
                    }
                    return Ok(());
                }
                let first = self.first_elements[index];
                if self.lengths[index] || first.is_some() {
                    let count = self.word(output)?;
                    let lanes = self.buffer_lanes(output)?;
                    let limit = (isize::MAX as i64 / size_of::<u64>() as i64) / lanes;
                    let full =
                        self.body
                            .b
                            .ins()
                            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, limit);
                    self.body.reject(full, self.body.failure);
                    if let Some(first) = first {
                        let value = self.word(*value)?;
                        let previous = self.body.b.use_var(first);
                        let empty = self.body.b.ins().icmp_imm(IntCC::Equal, count, 0);
                        let cell = self.body.b.ins().select(empty, value, previous);
                        self.body.b.def_var(first, cell);
                    }
                    let next = self.body.b.ins().iadd_imm(count, 1);
                    return self.write(output, &[next]);
                }
                let handle = self.buffer(output)?;
                if row_set(self.schema(output).body()) {
                    let args = self.row_key_arguments(handle, *value)?;
                    let status = self.call("mech_thin_flow_push_row_key", &args)?;
                    self.check_status(status);
                    return Ok(());
                }
                if maps::pair_set_entries(self.schema(output).body()).is_some() {
                    let mut args = vec![handle];
                    args.extend(self.get(*value));
                    let status = self.call("mech_thin_flow_push_pair_set_entry", &args)?;
                    self.check_status(status);
                    return Ok(());
                }
                if lines(self.schema(output).body()) {
                    return self.push_text_row(handle, *value);
                }
                let lanes = self.get(*value);
                if lanes.len() != self.buffer_lanes(output)? as usize {
                    return Err(backend("thin collection element lane count differs"));
                }
                if let Some(batch) = self.row_batches[collection_id] {
                    return self.batch_cell(batch, output, &lanes, None);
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
                if self.matrix_blocks[*collection as usize].is_some() {
                    return self.finish_matrix_blocks(*collection);
                }
                let batch = self.row_batches[*collection as usize];
                let collection = &self.plan.collections()[*collection as usize];
                if let Some(batch) = batch {
                    self.flush_batch(batch, collection.output())?;
                }
                if matches!(
                    collection.result(),
                    NativeCollectionResult::Histogram(_) | NativeCollectionResult::TextJoin(_)
                ) {
                    return Ok(());
                }
                let output = collection.output();
                if self.lengths[output.get() as usize] || self.first_elements[output.get() as usize].is_some()
                    || self.sum_overflow[output.get() as usize].is_some()
                    || self.pair_indices.discarded(output) || self.pair_text.discards(output)
                    || matches!(self.canonical_set_builder(collection.generators()),
                        Some(library::CanonicalSetBuilder::TaggedUnion))
                {
                    return Ok(());
                }
                if self.word_views.borrows_tails(output) { return Ok(()); }
                let handle = self.buffer(output)?;
                if lines(self.schema(output).body()) {
                    return self.write_text_row(output, handle);
                }
                if collection.kind() == mech_engine::ComprehensionKind::Set {
                    if !self.pair_indices.result_is_indexed(collection.generators())
                        && !self.filters_pair_counts(collection.generators())
                        && !self.builds_canonical_set(collection.generators())
                    {
                        self.deduplicate_set(output, handle)?;
                    }
                    if let Some(count) = word_set_cardinality(self.schema(output))? {
                        let length = self.buffer_length(output, handle)?;
                        let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, count as i64);
                        self.body.reject(wrong, self.body.failure);
                    }
                }
                let index = output.get() as usize;
                if !self.ascii_byte_rows[index]
                    && let Some((pointer_var, length_var)) = self.stable_word_views[index]
                {
                    let pointer = self.body.handle(Helper::Data, &[handle])?;
                    let words = self.body.raw(Helper::Length, &[handle])?;
                    let width = self.buffer_lanes(output)?;
                    let length = if width == 1 { words } else { self.body.b.ins().udiv_imm(words, width) };
                    self.body.b.def_var(pointer_var, pointer);
                    self.body.b.def_var(length_var, length);
                }
                if let Some(slot) = self.set_prefixes[index] {
                    self.build_set_prefix(slot, handle)?;
                }
                self.finish_pair_indices(output, handle)?;
                self.write(output, &[handle])
            }
            Action::HistogramFinish { collection } => {
                let collection = &self.plan.collections()[*collection as usize];
                let NativeCollectionResult::Histogram(sink) = collection.result() else {
                    return Err(backend("thin histogram requires its selected collection"));
                };
                let handle = self.buffer(sink.output())?;
                self.write(sink.output(), &[handle])
            }
            Action::TextJoinFinish { collection } => {
                let index = *collection as usize;
                let NativeCollectionResult::TextJoin(sink) = self.plan.collections()[index].result()
                else {
                    return Err(backend("thin text join requires its selected collection"));
                };
                let join = self.text_joins[index]
                    .ok_or_else(|| backend("thin text join has no buffer"))?;
                let buffer = self.body.b.use_var(join.buffer);
                let text = if let Some(indexed) = join.indexed {
                    self.finish_indexed_join(buffer, indexed)?
                } else {
                    self.full_text(buffer)?
                };
                self.write(sink.output(), &text)
            }
            Action::PrepareStringSpanSelector { collection }
            | Action::ProjectStringSpan { collection } => {
                // Emit the retained calls at their original sites, after
                // filtering the candidate. The following push consumes the
                // checked owner/start/length before the next iteration.
                let span = self.plan.collections().get(*collection as usize)
                    .and_then(|c| c.string_span_projection())
                    .ok_or_else(|| backend("missing thin string span projection"))?;
                if matches!(action, Action::PrepareStringSpanSelector { .. }) {
                    self.library(span.range_template(), span.operands(), span.selector(), iteration)
                } else {
                    self.library(
                        span.selection_template(), &[span.source(), span.selector()],
                        span.output(), iteration,
                    )
                }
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
                        lines, line_separator, item_separator, labels, include_targets, skip_invalid,
                    } => {
                        let [owner, start, length] = self.get(lines).try_into()
                            .map_err(|_| backend("invalid thin line span"))?;
                        let labels = self.buffer(labels)?;
                        let separators = u64::from(line_separator)
                            | (u64::from(item_separator) << 8);
                        let flags = separators | (u64::from(include_targets) << 16)
                            | (u64::from(skip_invalid) * pair_text::SKIP_INVALID_PAIRS);
                        if let Some((index, ordered)) = self.prebuilt_index(output) {
                            let packed = self.packed_indexes[output.get() as usize];
                            let delimiters = self.iconst(flags | (u64::from(ordered) << 17));
                            let parse = if packed {
                                "mech_thin_flow_parse_packed_pairs"
                            } else {
                                "mech_thin_flow_parse_indexed_pairs"
                            };
                            self.call(parse, &[index, target, labels, owner, start, length, delimiters])?
                        } else {
                            let delimiters = self.iconst(flags);
                            self.call("mech_thin_flow_parse_flat_pairs",
                                &[target, labels, owner, start, length, delimiters])?
                        }
                    }
                    pair_text::Input::ParsePairs { rows, separator, skip_invalid } => {
                        let rows = self.word(rows)?;
                        let separator = self.iconst(u64::from(separator) | (u64::from(skip_invalid) * pair_text::SKIP_INVALID_PAIRS));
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
        if let Some(builder) = self.canonical_set_builders[iteration as usize] {
            if let library::CanonicalSetBuilder::Copy { source, reuse_buffer: false } = builder {
                let Loop::Collection(generator) = plan else {
                    return Err(backend("thin canonical set copy requires a collection generator"));
                };
                let output = self.plan.collections()[generator.collection() as usize].output();
                let target = self.buffer(output)?;
                let source = self.word(source)?;
                let status = self.call("mech_thin_flow_copy_words", &[target, source])?;
                self.check_status(status);
            }
            return Ok(());
        }
        if let Some(expansion) = self.frontier_expansions[iteration as usize] {
            let Loop::Collection(generator) = plan else {
                return Err(backend("thin frontier expansion requires a collection generator"));
            };
            let output = self.plan.collections()[generator.collection() as usize].output();
            return self.expand_pair_frontier(expansion, output);
        }
        self.start_collection_word_views(iteration)?;
        let position = match plan {
            Loop::Tail(tail) => {
                if let Some(search) = self.layer_searches[iteration as usize] {
                    self.try_search(search, tail)?;
                }
                self.transfer_carrier(iteration, tail.seed(), tail.carrier(), false)?;
                self.start_banks(iteration, tail.carrier())?;
                return self.advance_bounded_reverse_append(iteration, tail);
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
                        let collection_id = generator.collection();
                        let count = self.body.b.use_var(frame.limit);
                        self.prepare_row_write(collection_id, count)?;
                        self.prepare_indexed_join(collection_id)?;
                        self.join_prefix(collection_id)?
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
                    let bank = self.bank_source(iteration);
                    let count = match bank {
                        Some((_, count)) => count,
                        None => self.buffer_length(*value, handle)?,
                    };
                    let output = self.plan.collections()[generator.collection() as usize].output();
                    let limit = if self.first_elements[output.get() as usize].is_some()
                        && library::projects_row_tag(self.facts, iteration)
                    {
                        let nonempty = self.body.b.ins().icmp_imm(IntCC::NotEqual, count, 0);
                        self.body.b.ins().uextend(types::I64, nonempty)
                    } else {
                        count
                    };
                    self.body.b.def_var(frame.limit, limit);
                    self.body.b.def_var(frame.owner, handle);
                    self.prepare_row_write(generator.collection(), limit)?;
                    if self.has_stable_word_source(iteration, *value) {
                        let pointer = match bank {
                            Some((base, _)) => base,
                            None => self.body.handle(Helper::Data, &[handle])?,
                        };
                        self.body.b.def_var(frame.first, pointer);
                        if bank.is_none() && self.appends_row(iteration, *value) {
                            // A growing Vec may reallocate. Never hand the host
                            // a span into the same allocation it will extend.
                            let target = self.buffer(output)?;
                            let separate = self.body.b.ins().icmp(IntCC::NotEqual, target, handle);
                            let [position] = self.graph_if(
                                separate,
                                |flow| {
                                    let status = flow.push_span(output, pointer, limit)?;
                                    flow.check_status(status);
                                    Ok([limit])
                                },
                                |_| Ok([zero]),
                            )?;
                            position
                        } else {
                            self.integer_chunks(iteration, *value, pointer, limit)?.unwrap_or(zero)
                        }
                    } else {
                        zero
                    }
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
                        || matrix::is_text_vector(self.schema(*value).body()) =>
                {
                    let [owner, start, length] = self
                        .get(*value)
                        .try_into()
                        .map_err(|_| backend("invalid thin text source"))?;
                    let end = self.body.b.ins().iadd(start, length);
                    let (position, limit) = if matrix::is_text_vector(self.schema(*value).body()) {
                        let materialized = self.body.b.ins().icmp_imm(
                            IntCC::Equal, start, text_rows::MATERIALIZED as i64,
                        );
                        let position = self.body.b.ins().select(materialized, zero, start);
                        let limit = self.body.b.ins().select(materialized, length, end);
                        (position, limit)
                    } else {
                        (start, end)
                    };
                    self.body.b.def_var(frame.owner, owner);
                    self.body.b.def_var(frame.first, start);
                    self.body.b.def_var(frame.limit, limit);
                    if let Some(map) = self.mapped_text(iteration) {
                        let row = self.plan.collections()[generator.collection() as usize].output();
                        let target = self.buffer(row)?;
                        let table = self.word(map)?;
                        let appended = self.call(
                            "mech_thin_flow_append_mapped_ascii",
                            &[target, table, owner, start, length],
                        )?;
                        self.body.b.ins().select(appended, limit, position)
                    } else if let Some(map) = self.ascii_projections[iteration as usize] {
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
                            position
                        }
                    } else {
                        position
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
            Source::Value(value) if row_set(self.schema(*value).body()) => {
                let source = self.body.b.use_var(frame.owner);
                self.read_row_key(source, cursor, output)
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
                    || matrix::is_text_vector(self.schema(*value).body()) =>
            {
                let mode = self.split_words.generator(iteration).map_or_else(
                    || u64::from(matrix::is_text_vector(self.schema(*value).body())),
                    |split| u64::from(split.separator) + 2,
                );
                // Mode 1 scans lines. Its high bit permits borrowing
                // immutable stdin directly for non-escaping projections.
                let borrow = mode == 1 && self.word_views.borrows_line(self.facts, output);
                let mode = self.iconst(mode | (u64::from(borrow) << 63));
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

    fn canonical_set_builder(&self, generators: &[u32]) -> Option<library::CanonicalSetBuilder> {
        let [iteration] = generators else { return None };
        self.canonical_set_builders[*iteration as usize]
    }

    fn builds_canonical_set(&self, generators: &[u32]) -> bool {
        generators.first().is_some_and(|&outer| {
            self.frontier_expansions[outer as usize].is_some()
                || self.canonical_set_builders[outer as usize].is_some()
        })
    }

    // Use only the ordinary contiguous generator. Other plans may consume
    // their whole source at initialization, bypassing individual pushes.
    fn direct_row_source(&self, iteration: u32) -> bool {
        let index = iteration as usize;
        let Loop::Collection(generator) = &self.plan.iterations()[index] else { return false };
        let Source::Value(source) = generator.source() else { return false };
        let kind = self.schema(*source).body();
        (words(kind) || aggregate_buffer(kind))
            && self.singleton_cells[source.get() as usize].is_none()
            && self.pair_indices.view(*source).is_none()
            && self.pair_indices.query_at(iteration).is_none()
            && !self.pair_indices.appends(iteration)
            && self.pair_text.inputs[index].is_none()
            && self.uniform_words[index].is_none()
            && self.ascii_projections[index].is_none()
            && self.frontier_expansions[index].is_none()
            && self.canonical_set_builders[index].is_none()
            && self.pair_count_filters[index].is_none()
    }

    fn prepare_row_write(&mut self, collection: u32, count: Value) -> Result<()> {
        let Some(pointer) = self.full_row_writes[collection as usize] else { return Ok(()) };
        if let Some(target) = self.bank_target(collection, count)? {
            self.body.b.def_var(pointer, target);
            return Ok(());
        }
        let output = self.plan.collections()[collection as usize].output();
        let handle = self.buffer(output)?;
        let lanes = self.buffer_lanes(output)?;
        let length = if lanes == 1 {
            count
        } else {
            let limit = isize::MAX as i64 / size_of::<u64>() as i64 / lanes;
            let too_long = self.body.b.ins().icmp_imm(IntCC::UnsignedGreaterThan, count, limit);
            self.body.reject(too_long, self.body.failure);
            self.body.b.ins().imul_imm(count, lanes)
        };
        let status = self.call("mech_thin_flow_resize_words", &[handle, length])?;
        self.check_status(status);
        let base = self.body.handle(Helper::DataMut, &[handle])?;
        self.body.b.def_var(pointer, base);
        Ok(())
    }

    fn has_stable_word_source(&self, iteration: u32, source: Id) -> bool {
        carriers::stable_word_source(self.plan, iteration, source)
    }

    fn buffer_lanes(&self, row: Id) -> Result<i64> {
        if maps::pair_set_entries(self.schema(row).body()).is_some() {
            return Err(backend("coordinate map entry rows require map conversion"));
        }
        let element = match self.schema(row).body() {
            S::Matrix { element, .. } => element,
            body @ S::Set { element, .. } if set_buffer(body) => element,
            _ => return Err(backend("thin buffer requires a supported matrix or set")),
        };
        let lanes = width(element)?;
        i64::try_from(lanes)
            .ok()
            .filter(|&lanes| lanes > 0)
            .ok_or_else(|| backend("invalid thin buffer element width"))
    }

    fn buffer_length(&mut self, row: Id, handle: Value) -> Result<Value> {
        if row_set(self.schema(row).body()) {
            return self.row_set_length(handle);
        }
        if let Some((_, length)) = self.private_row(row) {
            return Ok(length);
        }
        if let Some((_, length)) = self.stable_word_views[row.get() as usize] {
            return Ok(self.body.b.use_var(length));
        }
        let lanes = self.buffer_lanes(row)?;
        let length = if let Some((_, length)) = self.invariant_word_views.view(row) {
            self.body.b.use_var(length)
        } else {
            self.body.raw(Helper::Length, &[handle])?
        };
        Ok(if lanes == 1 {
            length
        } else {
            self.body.b.ins().udiv_imm(length, lanes)
        })
    }

    fn buffer_element(&mut self, row: Id, handle: Value, index: Value) -> Result<Vec<Value>> {
        let lanes = self.buffer_lanes(row)?;
        if let Some((pointer, length)) = self.stable_word_views[row.get() as usize]
            && !self.ascii_byte_rows[row.get() as usize]
        {
            let pointer = self.body.b.use_var(pointer);
            let length = self.body.b.use_var(length);
            let out_of_range = self.body.b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, index, length);
            self.body.reject(out_of_range, self.body.failure);
            return Ok(self.load_buffer_element(pointer, index, lanes));
        }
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

    fn equal_text_to(&mut self, left: &[Value], right: Id) -> Result<Value> {
        let literal = self.constant(right).and_then(|value| match value {
            ValueData::String(text) if text.len() <= 8 => {
                let mut bytes = [0; 8];
                bytes[..text.len()].copy_from_slice(text.as_bytes());
                Some((text.len(), u64::from_le_bytes(bytes)))
            }
            _ => None,
        });
        let Some((length, bytes)) = literal else {
            let right = self.get(right);
            return self.equal_text(left, &right);
        };
        let same_length = self.body.b.ins().icmp_imm(IntCC::Equal, left[2], length as i64);
        if length == 0 {
            return Ok(self.body.b.ins().uextend(types::I64, same_length));
        }
        let compare = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.body.b.append_block_param(done, types::I64);
        let zero = self.iconst(0);
        self.body.b.ins().brif(same_length, compare, &[], done, &[zero.into()]);
        self.body.b.switch_to_block(compare);
        let expected = self.iconst(bytes);
        let result = self.call("mech_thin_flow_equal_short_text", &[left[0], left[1], left[2], expected])?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, result, -1);
        self.body.reject(invalid, self.body.failure);
        self.body.b.ins().jump(done, &[result.into()]);
        self.body.b.switch_to_block(done);
        Ok(self.body.b.block_params(done)[0])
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
                        || matrix::is_text_vector(self.schema(*value).body()) =>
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
                self.branch_or_select(condition, yes, no)?;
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
                self.branch_or_select(condition, yes, no)?;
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
                        || self.canonical_set_builders[index].is_some()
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

    // A conditional choice between two already available integers can be
    // emitted as a select inside a comprehension. Require a single copy on
    // each path to the same result and join. In particular never speculate a
    // subscript, conversion, arithmetic check or a nested condition.
    fn branch_or_select(&mut self, condition: Value, yes: u32, no: u32) -> Result<()> {
        if self.predicated_push(condition, yes, no)?
            || self.select_arithmetic(condition, yes, no)?
        {
            return Ok(());
        }
        if let Some(iteration) = self.plan.blocks()[yes as usize].iteration()
            && matches!(self.plan.iterations()[iteration as usize], Loop::Collection(_))
            && let Some((a, output, join)) = self.copy_arm(yes, iteration)
            && let Some((b, other, next)) = self.copy_arm(no, iteration)
            && output == other && join == next
            && matches!(self.schema(output).body(), &I64 | &U64)
            && self.schema(a).body() == self.schema(output).body()
            && self.schema(b).body() == self.schema(output).body()
        {
            let on_true = self.word(a)?;
            let on_false = self.word(b)?;
            let chosen = self.body.b.ins().select(condition, on_true, on_false);
            self.write(output, &[chosen])?;
            self.body.b.ins().jump(self.blocks[join as usize], &[]);
        } else {
            self.branch(condition, yes, no);
        }
        Ok(())
    }

    fn copy_arm(&self, mut site: u32, iteration: u32) -> Option<(Id, Id, u32)> {
        // Bound the search even for cyclic control flow.
        for _ in 0..8 {
            let block = self.plan.blocks().get(site as usize)?;
            if block.iteration() != Some(iteration) {
                return None;
            }
            let Term::Scalar(End::Jump(next)) = block.terminator() else { return None };
            match block.action() {
                Action::Scalar(Scalar::None) => site = next,
                Action::Scalar(Scalar::Copy { source, output }) => return Some((*source, *output, next)),
                _ => return None,
            }
        }
        None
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
