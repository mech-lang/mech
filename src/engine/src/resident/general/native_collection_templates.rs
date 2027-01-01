//! Selected collection-leaf metadata, never an executor or a complete program.
//! No live shape, binder, kernel, source parser or preflight is invoked here.
use super::{node_inputs, node_output_slot};
#[path = "native_collection_template_image.rs"]
mod image;
#[path = "native_collection_lexical_index.rs"]
mod lexical_index;
#[path = "native_collection_shared_templates.rs"]
mod shared_image;
use crate::native_artifact::{NativeArtifactLoweringError as Error, f64_matrix::F64MatrixFactory};
pub use crate::resident::native_collection_semantics::NativeCollectionPrimitive;
use crate::{ArtifactSource, ExecutableNodeBody, OperationReference, ProgramArtifact};
pub(crate) use lexical_index::NativeCollectionLexicalCache;
use mech_core::{
    CellSlotId, FunctionCatalog, ImplementationMemoryClass, NodeId, OperationContractId,
    ProgramRevision, ResidentOperationKey, ResolvedOperationContract, Schema, SchemaBody, SchemaId,
};
pub(crate) use shared_image::NativeCollectionTemplateTable;
use std::sync::Arc;

/// This read-only record certifies the exact selected library implementation
/// and its symbolic canonical schemas. It is not permission to execute a call:
/// native consumers must still derive current NativeHost descriptors, validate
/// geometry, construct the exact BoundCall and admit storage/work before use.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct NativeCollectionOperationTemplate {
    revision: ProgramRevision,
    node: NodeId,
    target: CellSlotId,
    sources: Box<[ArtifactSource]>,
    leaf: SelectedCollectionLeaf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SelectedCollectionLeaf {
    primitive: NativeCollectionPrimitive,
    implementation_memory: ImplementationMemoryClass,
    f64_matrix: Option<F64MatrixFactory>,
    // A source selection and its prepared bindings share immutable descriptive
    // metadata. Source headers and every invocation cache remain separate.
    metadata: Arc<SelectedCollectionMetadata>,
}
#[derive(Debug, Eq, PartialEq)]
struct SelectedCollectionMetadata {
    selected_key: ResidentOperationKey,
    inputs: Box<[Schema]>,
    output: Schema,
    contract: ResolvedOperationContract,
}
#[cfg(test)]
#[test]
fn f64_matrix_factory_preserves_selected_leaf_footprint() {
    // Selected leaf headers contribute to caller geometry for every collection family.
    type HeaderWithoutFactory = (
        NativeCollectionPrimitive,
        Arc<SelectedCollectionMetadata>,
        ImplementationMemoryClass,
    );
    assert_eq!(
        core::alloc::Layout::new::<SelectedCollectionLeaf>(),
        core::alloc::Layout::new::<HeaderWithoutFactory>()
    );
}

impl serde::Serialize for SelectedCollectionLeaf {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Keep the existing wire inventory, field order and struct name.
        #[derive(serde::Serialize)]
        #[serde(rename = "SelectedCollectionLeaf")]
        struct Wire<'a> {
            selected_key: &'a ResidentOperationKey,
            primitive: NativeCollectionPrimitive,
            inputs: &'a [Schema],
            output: &'a Schema,
            contract: &'a ResolvedOperationContract,
            #[serde(serialize_with = "image::serialize_memory")]
            implementation_memory: ImplementationMemoryClass,
        }
        serde::Serialize::serialize(
            &Wire {
                selected_key: &self.metadata.selected_key,
                primitive: self.primitive,
                inputs: &self.metadata.inputs,
                output: &self.metadata.output,
                contract: &self.metadata.contract,
                implementation_memory: self.implementation_memory,
            },
            serializer,
        )
    }
}
impl NativeCollectionOperationTemplate {
    pub const fn program_revision(&self) -> ProgramRevision {
        self.revision
    }
    pub const fn node(&self) -> NodeId {
        self.node
    }
    pub const fn target(&self) -> CellSlotId {
        self.target
    }
    pub fn selected_key(&self) -> &ResidentOperationKey {
        &self.leaf.metadata.selected_key
    }
    #[inline]
    pub(crate) const fn f64_matrix_factory(&self) -> Option<F64MatrixFactory> {
        self.leaf.f64_matrix
    }
    pub const fn primitive(&self) -> NativeCollectionPrimitive {
        self.leaf.primitive
    }
    pub fn sources(&self) -> &[ArtifactSource] {
        &self.sources
    }
    pub fn inputs(&self) -> &[Schema] {
        &self.leaf.metadata.inputs
    }
    pub fn output(&self) -> &Schema {
        &self.leaf.metadata.output
    }
    pub fn contract(&self) -> &ResolvedOperationContract {
        &self.leaf.metadata.contract
    }
    /// Selected source-implementation metadata, not a native cost allowance.
    pub const fn implementation_memory(&self) -> ImplementationMemoryClass {
        self.leaf.implementation_memory
    }
}

/// Exact lexical operand identity, not a reconstructed root slot or a value.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum NativeCollectionLexicalSource {
    Control(crate::ControlValue),
    Comprehension(crate::ComprehensionValue),
}

/// A selected leaf inside the actual canonical Match/Activation, iteration or
/// comprehension tree. Its constructor searches that tree; callers cannot
/// substitute a fabricated block with a coincidentally equal block number.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct NativeCollectionLexicalTemplate {
    revision: ProgramRevision,
    owner: NodeId,
    block: crate::ControlBlockId,
    local: u32,
    sources: Box<[NativeCollectionLexicalSource]>,
    leaf: SelectedCollectionLeaf,
}
impl NativeCollectionLexicalTemplate {
    pub const fn program_revision(&self) -> ProgramRevision {
        self.revision
    }
    pub const fn owner(&self) -> NodeId {
        self.owner
    }
    pub const fn block(&self) -> crate::ControlBlockId {
        self.block
    }
    pub const fn local(&self) -> u32 {
        self.local
    }
    pub fn sources(&self) -> &[NativeCollectionLexicalSource] {
        &self.sources
    }
    pub fn selected_key(&self) -> &ResidentOperationKey {
        &self.leaf.metadata.selected_key
    }
    #[inline]
    pub(crate) const fn f64_matrix_factory(&self) -> Option<F64MatrixFactory> {
        self.leaf.f64_matrix
    }
    pub const fn primitive(&self) -> NativeCollectionPrimitive {
        self.leaf.primitive
    }
    pub fn inputs(&self) -> &[Schema] {
        &self.leaf.metadata.inputs
    }
    pub fn output(&self) -> &Schema {
        &self.leaf.metadata.output
    }
    pub fn contract(&self) -> &ResolvedOperationContract {
        &self.leaf.metadata.contract
    }
    pub const fn implementation_memory(&self) -> ImplementationMemoryClass {
        self.leaf.implementation_memory
    }
}

impl NativeCollectionPrimitive {
    pub const fn name(self) -> &'static str {
        match self {
            Self::CompositePack(_) => "core/composite-pack",
            Self::SetPack(_) => "set/define",
            Self::MatrixHorizontal(_) => "matrix/horzcat",
            Self::MatrixVertical(_) => "matrix/vertcat",
            Self::MatrixTranspose => "matrix/transpose",
            Self::MatrixMatmul => "matrix/matmul",
            Self::MatrixDot => "matrix/dot",
            Self::MatrixSolve => "matrix/solve",
            Self::MatrixRows => "access/rows",
            Self::MatrixColumns => "access/columns",
            Self::MatrixCoordinateIndices => "access/coordinate-indices",
            Self::MatrixIndexedAdd => "core/assign/indexed-axis/add",
            Self::MatrixIndexedSubtract => "core/assign/indexed-axis/sub",
            Self::MatrixAdd => "math/add",
            Self::MatrixSubtract => "math/sub",
            Self::MatrixMultiply => "math/mul",
            Self::MatrixDivide => "math/div",
            Self::MatrixSqrt => "math/sqrt",
            Self::MatrixRequireFinite => "core/require-finite",
            Self::MatrixRequireWhole => "core/require-whole",
            Self::F64Power => "math/pow",
            Self::F64Math(operation) => operation.name(),
            Self::EnumPack => "core/enum-pack",
            Self::RangeExclusive => "range/exclusive",
            Self::RangeInclusive => "range/inclusive",
            Self::SelectorRangeInclusive => "access/selector-range-inclusive",
            Self::SelectorRangeExclusive => "access/selector-range-exclusive",
            Self::SelectorRangeIncrementInclusive => "access/selector-range-inclusive-increment",
            Self::SelectorRangeIncrementExclusive => "access/selector-range-exclusive-increment",
            Self::RangeIncrementExclusive => "range/exclusive-increment",
            Self::RangeIncrementInclusive => "range/inclusive-increment",
            Self::StringScalarAccess
            | Self::MatrixScalarAccess
            | Self::MatrixCellAccess
            | Self::TupleScalarProjection
            | Self::MapKeyAccess => "access/scalar",
            Self::RecordFieldAccess => "access/column",
            Self::MatrixIndexedReplace => "core/assign/indexed-axis",
            Self::MatrixCellReplace => "core/assign/indexed-rectangle",
            Self::MapReplace => "core/assign/collection-entry",
            Self::SetContains => "set/element-of",
            Self::SetNotContains => "set/not-element-of",
            Self::SetSize => "set/size",
            Self::SetUnion => "set/union",
            Self::SetDifference => "set/difference",
            Self::SetIntersection => "set/intersection",
            Self::SetSubset => "set/subset",
            Self::StringEqual | Self::MatrixEqual => "compare/eq",
            Self::StringNotEqual => "compare/neq",
            Self::StringConcat => "string/concat",
            Self::Sum => "stats/sum",
            Self::SumColumns => "stats/sum/column",
            Self::SumRows => "stats/sum/row",
            #[cfg(feature = "sequence_sort")]
            Self::SortIndices | Self::SequenceValueSortIndices => "sequence/sort-indices",
            #[cfg(feature = "sequence_sort")]
            Self::TableSortIndices => "table/sort-indices",
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceWithCapacity => "sequence/with-capacity",
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceReserve => "sequence/reserve",
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceAppend => "sequence/append",
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceAppendLeBytes => "sequence/append-le-bytes",
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceAppendSublist => "sequence/append-sublist",
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceClear => "sequence/clear",
            Self::StringRangeAccess | Self::StringAllAccess | Self::MatrixRangeAccess => {
                "access/range"
            }
            #[cfg(feature = "convert")]
            Self::MatrixConversion
            | Self::SetExtentConversion
            | Self::UnsignedWordConversion
            | Self::OptionalU64Conversion
            | Self::OptionalI64Conversion
            | Self::OptionalF64Conversion
            | Self::ScalarTextConversion => "convert/kind",
            #[cfg(feature = "convert")]
            Self::MatrixToSetConversion => "convert/set",
            #[cfg(feature = "convert")]
            Self::MatrixToMapConversion => "convert/map",
            #[cfg(all(feature = "convert", feature = "pure_text"))]
            Self::GraphemeSetConversion => "convert/set",
            #[cfg(all(feature = "convert", feature = "pure_text"))]
            Self::JoinedGraphemeSetConversion => "convert/joined-graphemes",
            #[cfg(feature = "pure_text")]
            Self::JoinedLength => "text/joined-length",
            #[cfg(feature = "pure_text")]
            Self::JoinedFirstPosition => "text/joined-first-position",
            #[cfg(feature = "pure_text")]
            Self::TextLines => "text/lines",
            #[cfg(feature = "pure_text")]
            Self::TextSplit => "text/split",
            #[cfg(feature = "pure_text")]
            Self::TextSplitOnce => "text/split-once",
            #[cfg(feature = "pure_text")]
            Self::TextReplace => "text/replace",
            #[cfg(feature = "pure_text")]
            Self::NumberFormatRadix => "number/format-radix",
            #[cfg(feature = "pure_text")]
            Self::TextJoin | Self::TextJoinLines => "text/join",
            #[cfg(feature = "pure_text")]
            Self::SequenceLength => "sequence/length",
            #[cfg(feature = "pure_text")]
            Self::TextByteLength => "text/byte-length",
            #[cfg(feature = "pure_text")]
            Self::NumberFormat => "number/format",
            #[cfg(feature = "pure_text")]
            Self::NumberParseU64 => "number/parse-u64",
            #[cfg(feature = "map_ops")]
            Self::MapNew => "map/new",
            #[cfg(feature = "map_ops")]
            Self::MapInsert => "map/insert",
            #[cfg(feature = "map_ops")]
            Self::MapContainsKey => "map/contains-key",
            #[cfg(feature = "map_ops")]
            Self::StringHistogram => "map/histogram",
            #[cfg(feature = "map_ops")]
            Self::StringMapKeys => "map/keys",
            #[cfg(feature = "map_ops")]
            Self::StringMapValues => "map/values",
        }
    }
    pub const fn arity(self) -> usize {
        match self {
            Self::CompositePack(arity)
            | Self::SetPack(arity)
            | Self::MatrixHorizontal(arity)
            | Self::MatrixVertical(arity) => arity,
            Self::MatrixIndexedReplace
            | Self::MatrixIndexedAdd
            | Self::MatrixIndexedSubtract
            | Self::MatrixCellAccess
            | Self::MapReplace => 3,
            Self::MatrixCellReplace | Self::SelectorRangeInclusive | Self::SelectorRangeExclusive => 4,
            Self::SelectorRangeIncrementInclusive | Self::SelectorRangeIncrementExclusive => 5,
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceAppendLeBytes => 3,
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceAppendSublist => 4,
            #[cfg(feature = "map_ops")]
            Self::MapNew => 0,
            #[cfg(feature = "map_ops")]
            Self::MapInsert => 3,
            #[cfg(feature = "map_ops")]
            Self::MapContainsKey => 2,
            #[cfg(feature = "sequence_sort")]
            Self::SortIndices => 4,
            #[cfg(feature = "sequence_sort")]
            Self::TableSortIndices | Self::SequenceValueSortIndices => 2,
            Self::RangeIncrementExclusive | Self::RangeIncrementInclusive => 3,
            Self::RangeExclusive
            | Self::EnumPack
            | Self::RangeInclusive
            | Self::StringScalarAccess
            | Self::MatrixScalarAccess
            | Self::TupleScalarProjection
            | Self::RecordFieldAccess
            | Self::MapKeyAccess
            | Self::SetContains
            | Self::SetNotContains
            | Self::SetUnion
            | Self::SetDifference
            | Self::SetIntersection
            | Self::SetSubset
            | Self::StringEqual
            | Self::MatrixEqual
            | Self::StringNotEqual
            | Self::StringConcat
            | Self::MatrixMatmul
            | Self::MatrixDot
            | Self::MatrixSolve
            | Self::MatrixRows
            | Self::MatrixColumns
            | Self::MatrixCoordinateIndices
            | Self::MatrixAdd
            | Self::MatrixSubtract
            | Self::MatrixMultiply
            | Self::MatrixDivide
            | Self::F64Power
            | Self::MatrixRangeAccess
            | Self::StringRangeAccess => 2,
            Self::F64Math(operation) => operation.arity(),
            #[cfg(feature = "pure_text")]
            Self::TextJoin | Self::TextJoinLines | Self::JoinedFirstPosition | Self::NumberFormat
                | Self::NumberFormatRadix | Self::TextSplitOnce => 2,
            #[cfg(feature = "pure_text")]
            Self::TextReplace => 3,
            #[cfg(feature = "sequence_buffers")]
            Self::SequenceWithCapacity | Self::SequenceReserve | Self::SequenceAppend => 2,
            _ => 1,
        }
    }
}

fn unsupported(node: NodeId, feature: &'static str) -> Error {
    Error::UnsupportedNode { node, feature }
}
fn schema(artifact: &ProgramArtifact, id: SchemaId) -> Result<Schema, Error> {
    artifact
        .schemas()
        .get(id)
        .cloned()
        .ok_or(Error::UnsupportedSchema { schema: id })
}
fn source_schema_id(artifact: &ProgramArtifact, source: ArtifactSource) -> Result<SchemaId, Error> {
    match source {
        ArtifactSource::Slot(slot) => artifact
            .slots()
            .get(slot.get() as usize)
            .map(|slot| slot.schema),
        ArtifactSource::Constant(constant) => artifact
            .constants()
            .get(constant)
            .map(|value| value.schema()),
    }
    .ok_or(Error::InvalidBinding { node: None })
}
fn is_matrix(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Matrix { dimensions, .. } if dimensions.len() == 2)
}
fn is_matrix_of(body: &SchemaBody, width: mech_core::FloatWidth) -> bool {
    matches!(body, SchemaBody::Matrix { element, dimensions }
        if dimensions.len() == 2
            && element.as_ref() == &SchemaBody::FloatingPoint(width))
}
fn is_f64_matrix(body: &SchemaBody) -> bool {
    is_matrix_of(body, mech_core::FloatWidth::W64)
}
// The selected library checks live dimensions and retains the source width.
// Specialization by F64MatrixFactory still requires W64 on every operand.
fn same_float_matrices(inputs: &[Schema], output: &SchemaBody) -> bool {
    [mech_core::FloatWidth::W32, mech_core::FloatWidth::W64]
        .into_iter()
        .any(|width| is_matrix_of(output, width)
            && inputs.iter().all(|input| is_matrix_of(input.body(), width)))
}
#[cfg(any(feature = "pure_text", feature = "map_ops"))]
fn is_string_matrix(body: &SchemaBody, row: bool) -> bool {
    matches!(body, SchemaBody::Matrix { element, dimensions }
        if element.as_ref() == &SchemaBody::String && dimensions.len() == 2
        && (!row || dimensions[0] == mech_core::DimensionExpr::Constant(1)))
}
#[cfg(any(feature = "pure_text", feature = "map_ops", feature = "convert"))]
fn is_u64(body: &SchemaBody) -> bool {
    body == &SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)
}

#[cfg(feature = "convert")]
fn optional_text_number(inputs: &[Schema], output: &Schema) -> Option<mech_core::TextNumberKind> {
    let [input] = inputs else { return None };
    let (source, target) = match (input.body(), output.body()) {
        (
            SchemaBody::Matrix {
                element: source,
                dimensions: from,
            },
            SchemaBody::Matrix {
                element: target,
                dimensions: to,
            },
        ) if from.len() == 2 && from == to => (source.as_ref(), target.as_ref()),
        pair => pair,
    };
    if source != &SchemaBody::String {
        return None;
    }
    let SchemaBody::Option(payload) = target else { return None };
    mech_core::TextNumberKind::from_schema(payload)
}

#[cfg(feature = "convert")]
fn is_scalar_text_conversion(inputs: &[Schema], output: &Schema) -> bool {
    let [source] = inputs else {
        return false;
    };
    if output.body() != &SchemaBody::String
        || !crate::resident::conversion::scalar_text_source(source.body())
    {
        return false;
    }
    let (Ok(from), Ok(to)) = (
        mech_core::ResolvedType::from_schema_body(source.body(), &[]),
        mech_core::ResolvedType::from_schema_body(output.body(), &[]),
    ) else {
        return false;
    };
    mech_core::plan_explicit_cast(&from, &to).is_ok()
}

#[cfg(feature = "convert")]
fn is_unsigned_word_conversion(inputs: &[Schema], output: &Schema) -> bool {
    fn word(body: &SchemaBody) -> bool {
        matches!(
            body,
            SchemaBody::UnsignedInteger(
                mech_core::IntegerWidth::W8
                    | mech_core::IntegerWidth::W16
                    | mech_core::IntegerWidth::W32
                    | mech_core::IntegerWidth::W64
            )
        )
    }
    let [input] = inputs else {
        return false;
    };
    input.dimension_parameters().is_empty()
        && output.dimension_parameters().is_empty()
        && input.body() != output.body()
        && word(input.body())
        && word(output.body())
}
fn is_shallow_atomic(body: &SchemaBody) -> bool {
    matches!(
        body,
        SchemaBody::Bool
            | SchemaBody::Id
            | SchemaBody::Index
            | SchemaBody::String
            | SchemaBody::UnsignedInteger(_)
            | SchemaBody::SignedInteger(_)
            | SchemaBody::FloatingPoint(_)
    )
}
fn is_shallow_matrix(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Matrix { element, dimensions }
        if dimensions.len() == 2 && is_shallow_atomic(element))
}
// Fixed-schema aggregate elements use the maintained snapshot constructor and
// scalar selection and indexed replacement. Dynamic child containers are not
// admitted by this path.
fn is_matrix_value_element(body: &SchemaBody) -> bool {
    is_shallow_atomic(body)
        || match body {
            SchemaBody::Record(fields) => fields
                .iter()
                .all(|field| is_matrix_value_element(&field.schema)),
            SchemaBody::Tuple(items) => items.iter().all(is_matrix_value_element),
            SchemaBody::Enum { variants, .. } => variants.iter().all(|v| v.payload.is_none()),
            SchemaBody::Option(inner) => is_matrix_value_element(inner),
            _ => false,
        }
}
fn is_map_payload(body: &SchemaBody) -> bool {
    is_shallow_atomic(body)
        || matches!(body, SchemaBody::Tuple(items) if items.iter().all(is_map_payload))
}

fn is_value_matrix(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Matrix { element, dimensions }
        if dimensions.len() == 2 && is_matrix_value_element(element))
}
#[cfg(feature = "map_ops")]
fn is_count_map(body: &SchemaBody) -> bool {
    crate::intrinsics::map_ops::is_count_map(body)
}

// Canonical carriers may combine scalar fields, sets, maps and word buffers. Tuple/record constructors resolve dynamic child dimensions at bind.
// This only selects the existing composite/enum constructors: their binders
// still validate exact child schemas and admit recursive payload copies.
fn is_native_state_carrier(body: &SchemaBody) -> bool {
    is_shallow_atomic(body)
        || crate::native_artifact::structural_values::carrier_matrix(body)
        || match body {
            SchemaBody::Map { key, value, .. } => {
                (is_shallow_atomic(key) && is_map_payload(value))
                    || super::native_comprehension_lowering::coordinate_map(key, value)
            }
            SchemaBody::Set { element, .. } => {
                is_shallow_atomic(element)
                    || super::native_comprehension_lowering::is_u64_pair(element)
                    || super::native_comprehension_lowering::is_u64_row_key(element)
            }
            SchemaBody::Enum { variants, .. } => variants.iter().all(|v| v.payload.is_none()),
            SchemaBody::Tuple(items) => items.iter().all(is_native_state_carrier),
            SchemaBody::Record(fields) => fields
                .iter()
                .all(|field| is_native_state_carrier(&field.schema)),
            _ => false,
        }
}

fn set_algebra_schemas(
    primitive: NativeCollectionPrimitive,
    inputs: &[Schema],
    output: &Schema,
) -> bool {
    use mech_core::{
        DimensionParameterDeclaration, DimensionParameterId, DimensionParameterOrigin,
        ResolvedType, TypeConstraintEnvironment, TypeConstraintOrigin, set_difference,
        set_intersection, set_union,
    };

    let resolve = |schema: &Schema| {
        let parameters = schema
            .dimension_parameters()
            .iter()
            .enumerate()
            .map(|(index, parameter)| DimensionParameterDeclaration {
                id: DimensionParameterId::new(index as u32),
                origin: DimensionParameterOrigin::Explicit,
                lifetime: parameter.lifetime(),
                lower_bound: parameter.lower_bound().clone(),
                upper_bound: parameter.upper_bound().cloned(),
            })
            .collect::<Vec<_>>();
        ResolvedType::from_schema_body(schema.body(), &parameters)
    };
    let [left, right] = inputs else { return false };
    let SchemaBody::Set { element, cardinality } = output.body() else { return false };
    let open_result = matches!(cardinality, mech_core::CardinalitySpec::Dynamic { upper_bound: None })
        && (output.dimension_parameters().is_empty()
            || (crate::artifact::is_u64_row_key(element)
                && output.dimension_parameters().iter().all(|p| p.lifetime() == mech_core::DimensionLifetime::Turn)));
    if ![left, right].iter().all(|input| {
        matches!(input.body(), SchemaBody::Set { element: item, .. } if item == element)
    }) {
        return false;
    }
    let Ok(scheme) = (match primitive {
        NativeCollectionPrimitive::SetUnion => set_union(),
        NativeCollectionPrimitive::SetDifference => set_difference(),
        NativeCollectionPrimitive::SetIntersection => set_intersection(),
        _ => return false,
    }) else {
        return false;
    };
    let (Ok(left), Ok(right), Ok(output)) = (resolve(left), resolve(right), resolve(output))
    else {
        return false;
    };
    let inputs = [left, right];
    let environment = TypeConstraintEnvironment::new(TypeConstraintOrigin::new(primitive.name(), None));
    environment.solve_scheme(&scheme, &inputs, None).is_ok_and(|selected| {
        // The scheme relates this result to the actual operand counts. A
        // producer may also have proved a bound on an operand (e.g. union).
        // Close those upstream proofs at the port, retaining this operation's
        // bound and its independent count variables. Never weaken a requested
        // result, a key dimension or a conversion.
        let [actual] = selected.outputs.as_ref() else { return false };
        let local_counts = || {
            use mech_core::{DimensionExpr, DimensionLifetime, KindExpr};
            let KindExpr::Set { cardinality: DimensionExpr::Parameter(result), .. } = actual.kind()
            else { return false };
            if !is_shallow_atomic(element) {
                return false;
            }
            let mut parameters = actual.dimension_parameters().to_vec();
            for p in &mut parameters {
                if p.id != *result && p.lifetime == DimensionLifetime::Turn {
                    p.upper_bound = None;
                }
            }
            ResolvedType::new(actual.kind().clone(), parameters.into_boxed_slice())
                .is_ok_and(|projected| projected == output)
        };
        (open_result || actual == &output || local_counts())
            && selected
                .conversions
                .iter()
                .zip(&inputs)
                .all(|(conversion, input)| &conversion.target == input)
    })
}

// Selecting columns from a single word row is a flat gather. Only the
// selector determines the output width, including its turn parameters.
fn word_row_columns(inputs: &[Schema], output: &Schema) -> bool {
    use mech_core::{DimensionExpr::Constant, IntegerWidth::W64};
    fn row(schema: &Schema) -> Option<(&SchemaBody, &mech_core::DimensionExpr)> {
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = schema.body()
        else {
            return None;
        };
        let [Constant(1), width] = dimensions.as_ref() else {
            return None;
        };
        matches!(
            element.as_ref(),
            SchemaBody::UnsignedInteger(W64) | SchemaBody::Index
        )
        .then_some((element.as_ref(), width))
    }
    let [source, selector] = inputs else {
        return false;
    };
    matches!((row(source), row(selector), row(output)),
        (Some((value, _)), Some((_, count)), Some((result, width)))
            if value == result && count == width
                && selector.dimension_parameters() == output.dimension_parameters())
}

fn matrix_equality_schemas(inputs: &[Schema], output: &Schema) -> bool {
    fn element(body: &SchemaBody) -> Option<&SchemaBody> {
        match body {
            SchemaBody::Matrix { element, dimensions } if dimensions.len() == 2 => {
                Some(element.as_ref())
            }
            SchemaBody::Matrix { .. } => None,
            scalar => Some(scalar),
        }
    }

    let [left, right] = inputs else { return false };
    if !is_matrix(left.body()) && !is_matrix(right.body()) {
        return false;
    }
    let (Some(left), Some(right)) = (element(left.body()), element(right.body())) else {
        return false;
    };
    left == right
        && (matches!(left, SchemaBody::Index | SchemaBody::String)
            || crate::native_artifact::NativeScalarKind::from_schema_body(left).is_some())
        && matches!(output.body(), SchemaBody::Matrix { element, dimensions }
            if dimensions.len() == 2 && element.as_ref() == &SchemaBody::Bool)
}

#[cfg(feature = "convert")]
fn set_extent_conversion(inputs: &[Schema], output: &Schema) -> bool {
    use mech_core::{CardinalitySpec, DimensionExpr, DimensionLifetime};
    fn element(schema: &Schema) -> Option<&SchemaBody> {
        let SchemaBody::Set { element, cardinality } = schema.body() else {
            return None;
        };
        if crate::artifact::is_u64_row_key(element) {
            let open = match cardinality {
                CardinalitySpec::Dynamic { upper_bound: None } => true,
                CardinalitySpec::Exact(DimensionExpr::Parameter(id)) => schema
                    .dimension_parameters()
                    .get(id.get() as usize)
                    .is_some_and(|p| p.lifetime() == DimensionLifetime::Turn
                        && p.lower_bound() == &DimensionExpr::Constant(0)
                        && p.upper_bound().is_none()),
                _ => false,
            };
            return open.then_some(element.as_ref());
        }
        let unbounded = match (cardinality, schema.dimension_parameters()) {
            (CardinalitySpec::Dynamic { upper_bound: None }, []) => true,
            (CardinalitySpec::Exact(DimensionExpr::Parameter(id)), [parameter]) => {
                id.get() == 0
                    && parameter.lifetime() == DimensionLifetime::Turn
                    && parameter.lower_bound() == &DimensionExpr::Constant(0)
                    && parameter.upper_bound().is_none()
            }
            _ => false,
        };
        (unbounded && (is_u64(element) || super::native_comprehension_lowering::is_u64_pair(element)))
            .then_some(element.as_ref())
    }

    // An unbounded set can carry its current length as a free turn dimension.
    // Both schemas describe the same elements, with no length check to erase.
    matches!(inputs, [source] if crate::artifact::widens_row_set(source, output)
        || element(source).is_some_and(|body| element(output) == Some(body)))
}

/// A row can retain its first axis or bind both extents. Every free
/// parameter must be independent and unrestricted in this turn.
/// Consumers still have to prove row geometry and element identity.
#[cfg(any(feature = "convert", feature = "sequence_buffers"))]
pub(super) fn free_row_target(target: &Schema) -> bool {
    use mech_core::{DimensionExpr as D, DimensionLifetime};
    let SchemaBody::Matrix { dimensions, .. } = target.body() else {
        return false;
    };
    let parameters = target.dimension_parameters();
    let independent = match (dimensions.as_ref(), parameters) {
        ([D::Constant(1), D::Parameter(n)], [_]) => n.get() == 0,
        ([D::Parameter(m), D::Parameter(n)], [_, _]) => m != n,
        _ => false,
    };
    independent
        && parameters.iter().all(|axis| {
            axis.lifetime() == DimensionLifetime::Turn
                && axis.lower_bound() == &D::Constant(0)
                && axis.upper_bound().is_none()
        })
}

#[cfg(feature = "convert")]
fn opens_row(source: &Schema, target: &Schema) -> bool {
    use mech_core::DimensionExpr as D;
    matches!((source.body(), target.body()),
        (SchemaBody::Matrix { element: a, dimensions },
         SchemaBody::Matrix { element: b, .. })
            if a == b && matches!(dimensions.as_ref(), [D::Constant(1), _]))
        && free_row_target(target)
}

#[cfg(feature = "convert")]
impl crate::native_artifact::NativeProgramLibraryTemplate {
    /// Recheck the selected conversion against both live operand schemas
    /// before a native consumer can reuse the source row and its owner.
    pub fn opens_row(&self, source: &Schema, target: &Schema) -> bool {
        self.primitive() == NativeCollectionPrimitive::MatrixConversion
            && self.inputs() == std::slice::from_ref(source)
            && self.output() == target
            && opens_row(source, target)
    }
}

fn validate_schemas(
    primitive: NativeCollectionPrimitive,
    inputs: &[Schema],
    output: &Schema,
) -> bool {
    if inputs.len() != primitive.arity() {
        return false;
    }
    if matches!(
        primitive,
        NativeCollectionPrimitive::StringEqual
            | NativeCollectionPrimitive::StringNotEqual
            | NativeCollectionPrimitive::StringConcat
    ) && (!output.dimension_parameters().is_empty()
        || inputs
            .iter()
            .any(|input| !input.dimension_parameters().is_empty()))
    {
        return false;
    }
    let declared_output = output;
    let output = output.body();
    if let NativeCollectionPrimitive::CompositePack(_) = primitive {
        return match output {
            SchemaBody::Map { key, value, .. } => {
                inputs.len() % 2 == 0
                    && is_shallow_atomic(key)
                    && is_map_payload(value)
                    && inputs.chunks_exact(2).all(|pair| {
                        pair[0].body() == key.as_ref() && pair[1].body() == value.as_ref()
                    })
            }
            SchemaBody::Table {columns, rows: mech_core::CardinalitySpec::Exact(_)} if !inputs.is_empty() && columns.len() == inputs.len() && columns.iter().zip(inputs).all(|(col, arg)| {
                matches!(arg.body(), SchemaBody::Matrix {element, dimensions} if mech_core::table_vector_axis(dimensions).is_some() && **element == col.schema && mech_core::is_table_vector_element(element))
            }) => true,
            SchemaBody::Table { columns, rows: mech_core::CardinalitySpec::Exact(mech_core::DimensionExpr::Constant(n)) } => {
                usize::try_from(*n).ok().and_then(|n| columns.len().checked_mul(n)) == Some(inputs.len())
                    && columns.iter().all(|column| is_shallow_atomic(&column.schema))
                    && inputs.iter().enumerate().all(|(i, input)| input.body() == &columns[i / *n as usize].schema)
            }
            SchemaBody::Tuple(elements) => {
                elements.len() == inputs.len()
                    && elements.iter().zip(inputs).all(|(element, input)| {
                        is_native_state_carrier(element)
                            && crate::native_artifact::structural_values::carrier_component_matches(
                                element,
                                input.body(),
                            )
                    })
            }
            SchemaBody::Record(fields) => {
                fields.len() == inputs.len()
                    && fields.iter().zip(inputs).all(|(field, input)| {
                        is_native_state_carrier(&field.schema)
                            && crate::native_artifact::structural_values::carrier_component_matches(
                                &field.schema,
                                input.body(),
                            )
                    })
            }
            _ => false,
        };
    }
    if matches!(
        primitive,
        NativeCollectionPrimitive::MatrixHorizontal(_)
            | NativeCollectionPrimitive::MatrixVertical(_)
    ) {
        return matches!(output, SchemaBody::Matrix { element, dimensions }
            if dimensions.len() == 2 && is_matrix_value_element(element)
                && inputs.iter().all(|input| input.body() == element.as_ref()
                    || matches!(input.body(), SchemaBody::Matrix { element: child, dimensions }
                        if dimensions.len() == 2 && child == element)));
    }
    #[cfg(feature = "map_ops")]
    if primitive == NativeCollectionPrimitive::MapNew {
        return matches!(
            output,
            SchemaBody::Map {
                cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None },
                ..
            }
        );
    }
    let Some(first) = inputs.first().map(Schema::body) else {
        return false;
    };
    match primitive {
        // A word gather has its own shape contract. Other column selections
        // continue through the floating matrix checks below.
        NativeCollectionPrimitive::MatrixColumns if word_row_columns(inputs, declared_output) => {
            true
        }
        NativeCollectionPrimitive::MatrixTranspose => matches!((first, output),
            (SchemaBody::Matrix { element: left, dimensions: a }, SchemaBody::Matrix { element: right, dimensions: b })
                if a.len() == 2 && b.len() == 2 && left == right
                    && (left.as_ref() == &SchemaBody::String
                        || is_matrix_of(first, mech_core::FloatWidth::W32)
                        || crate::native_artifact::NativeScalarKind::from_schema_body(left).is_some())),
        NativeCollectionPrimitive::MatrixEqual => matrix_equality_schemas(inputs, declared_output),
        // Keep this as a checked call to the registered boundary factory.
        // A witness certifies its implementation, not the input values.
        NativeCollectionPrimitive::MatrixRequireFinite => {
            inputs.len() == 1 && &inputs[0] == declared_output && same_float_matrices(inputs, output)
        }
        NativeCollectionPrimitive::MatrixSqrt => is_f64_matrix(first) && is_f64_matrix(output),
        NativeCollectionPrimitive::MatrixRequireWhole => {
            // The checked identity cannot change either dimension or any
            // element bits. Keep the scalar identity on its own native path.
            is_f64_matrix(first) && inputs[0] == *declared_output
        }
        NativeCollectionPrimitive::F64Math(crate::native_scalar::NativeF64Math::Exp)
            if is_matrix(first) => same_float_matrices(inputs, output),
        NativeCollectionPrimitive::F64Math(_) => {
            let scalar = &SchemaBody::FloatingPoint(mech_core::FloatWidth::W64);
            output == scalar
                && declared_output.dimension_parameters().is_empty()
                && inputs.iter().all(|input| {
                    input.body() == scalar && input.dimension_parameters().is_empty()
                })
        }
        NativeCollectionPrimitive::F64Power => {
            let scalar = &SchemaBody::FloatingPoint(mech_core::FloatWidth::W64);
            (is_f64_matrix(output) || output == scalar)
                && inputs.iter().all(|input| {
                    input.body() == scalar || (is_f64_matrix(output) && is_f64_matrix(input.body()))
                })
        }
        NativeCollectionPrimitive::MatrixMatmul => same_float_matrices(inputs, output),
        NativeCollectionPrimitive::MatrixSolve => {
            is_f64_matrix(first) && is_f64_matrix(inputs[1].body()) && is_f64_matrix(output)
        }
        NativeCollectionPrimitive::MatrixDot => {
            is_f64_matrix(first)
                && is_f64_matrix(inputs[1].body())
                && output == &SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
        }
        NativeCollectionPrimitive::MatrixRows | NativeCollectionPrimitive::MatrixColumns => {
            let selector = inputs[1].body();
            same_float_matrices(&inputs[..1], output)
                && (mech_core::is_positional_selector_schema(selector)
                    || matches!(selector, SchemaBody::Matrix { element, dimensions }
                        if dimensions.len() == 2 && mech_core::is_positional_selector_schema(element)))
        }
        NativeCollectionPrimitive::MatrixCoordinateIndices => {
            let SchemaBody::Matrix { dimensions, .. } = inputs[1].body() else { return false; };
            is_value_matrix(first)
                && mech_core::selector::is_coordinate_pair_selector_schema(inputs[1].body())
                && matches!(output, SchemaBody::Matrix { element, dimensions: result }
                    if result == dimensions
                        && element.as_ref() == &SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64))
        }
        NativeCollectionPrimitive::MatrixAdd
        | NativeCollectionPrimitive::MatrixSubtract
        | NativeCollectionPrimitive::MatrixMultiply
        | NativeCollectionPrimitive::MatrixDivide => {
            // Scalar arithmetic retains the direct native scalar path. These
            // witnesses select only the maintained matrix/broadcast binders;
            // the live binder still checks exact broadcast geometry.
            let arithmetic_schemas = |kind| {
                let matrix = |body: &SchemaBody| {
                    matches!(body, SchemaBody::Matrix { element, dimensions }
                        if dimensions.len() == 2 && element.as_ref() == &kind)
                };
                matrix(output)
                    && inputs.iter().all(|input| input.body() == &kind || matrix(input.body()))
                    && inputs.iter().any(|input| matrix(input.body()))
            };
            arithmetic_schemas(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64))
                || arithmetic_schemas(SchemaBody::FloatingPoint(mech_core::FloatWidth::W32))
                || (!matches!(primitive, NativeCollectionPrimitive::MatrixDivide)
                    && arithmetic_schemas(SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)))
        }
        NativeCollectionPrimitive::CompositePack(_)
        | NativeCollectionPrimitive::MatrixHorizontal(_)
        | NativeCollectionPrimitive::MatrixVertical(_) => unreachable!("validated above"),
        #[cfg(feature = "map_ops")]
        NativeCollectionPrimitive::MapNew => unreachable!("validated above"),
        #[cfg(feature = "map_ops")]
        NativeCollectionPrimitive::MapContainsKey => matches!(first,
            SchemaBody::Map { key, .. } if inputs[1].body() == key.as_ref()
                && output == &SchemaBody::Bool),
        #[cfg(feature = "map_ops")]
        NativeCollectionPrimitive::MapInsert => matches!((first, output),
            (SchemaBody::Map { key, value, .. }, SchemaBody::Map {
                key: out_key, value: out_value,
                cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None },
            }) if key == out_key && value == out_value
                && inputs[1].body() == key.as_ref() && inputs[2].body() == value.as_ref()),
        NativeCollectionPrimitive::EnumPack => {
            first == &SchemaBody::Index
                && inputs[0].dimension_parameters().is_empty()
                && is_native_state_carrier(inputs[1].body())
                && matches!(output, SchemaBody::Enum { variants, .. } if variants.iter()
                    .any(|variant| variant.payload.as_ref().is_some_and(|expected|
                        crate::native_artifact::structural_values::carrier_component_matches(expected, inputs[1].body()))))
        }
        NativeCollectionPrimitive::StringAllAccess => {
            first == &SchemaBody::String && output == &SchemaBody::String
        }
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::MatrixConversion => {
            (is_shallow_matrix(first) && is_shallow_matrix(output))
                || (matches!(first, SchemaBody::Matrix { element, .. }
                    if crate::is_control_fixed_aggregate_element(element))
                    && opens_row(&inputs[0], declared_output))
        }
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::SetExtentConversion => set_extent_conversion(inputs, declared_output),
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::UnsignedWordConversion => {
            is_unsigned_word_conversion(inputs, declared_output)
        }
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::ScalarTextConversion => is_scalar_text_conversion(inputs, declared_output),
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::OptionalU64Conversion => {
            optional_text_number(inputs, declared_output) == Some(mech_core::TextNumberKind::U64)
        }
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::OptionalI64Conversion => {
            optional_text_number(inputs, declared_output) == Some(mech_core::TextNumberKind::I64)
        }
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::OptionalF64Conversion => {
            optional_text_number(inputs, declared_output) == Some(mech_core::TextNumberKind::F64)
        }
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::MatrixToSetConversion => {
            crate::resident::set_conversion::conversion_plan(&inputs[0], declared_output).is_ok()
        }
        #[cfg(feature = "convert")]
        NativeCollectionPrimitive::MatrixToMapConversion => {
            crate::resident::set_conversion::map_conversion_plan(&inputs[0], declared_output).is_ok()
        }
        #[cfg(all(feature = "convert", feature = "pure_text"))]
        NativeCollectionPrimitive::GraphemeSetConversion
        | NativeCollectionPrimitive::JoinedGraphemeSetConversion => {
            first == &SchemaBody::String
                && crate::resident::set_conversion::supports_grapheme_set_target(declared_output)
        }
        NativeCollectionPrimitive::TupleScalarProjection => {
            mech_core::is_positional_selector_schema(inputs[1].body())
                && crate::native_artifact::structural_values::supported(output)
                && matches!(first, SchemaBody::Tuple(fields) if fields.iter().any(|field|
                    crate::native_artifact::structural_values::carrier_component_matches(output, field)))
        }
        NativeCollectionPrimitive::RecordFieldAccess => {
            inputs[1].body() == &SchemaBody::Id && match first {
                SchemaBody::Record(fields) => is_native_state_carrier(output) && fields.iter().any(|field|
                    crate::native_artifact::structural_values::carrier_component_matches(output, &field.schema)),
                SchemaBody::Table { columns, rows: mech_core::CardinalitySpec::Exact(_) } => {
                    matches!(output, SchemaBody::Matrix { element, dimensions }
                        if dimensions.len() == 2 && dimensions[1] == mech_core::DimensionExpr::Constant(1)
                            && mech_core::is_table_vector_element(element) && columns.iter().any(|column| column.schema == **element))
                }
                _ => false,
            }
        }
        NativeCollectionPrimitive::MatrixScalarAccess => {
            let selector = inputs[1].body();
            let positional = mech_core::is_positional_selector_schema(selector)
                || matches!(selector, SchemaBody::Matrix { element, dimensions }
                    if dimensions.len() == 2 && mech_core::is_positional_selector_schema(element));
            is_value_matrix(first)
                && positional
                && matches!(first, SchemaBody::Matrix { element, .. } if element.as_ref() == output)
        }
        NativeCollectionPrimitive::MatrixCellAccess => {
            is_value_matrix(first)
                && inputs[1..]
                    .iter()
                    .all(|input| mech_core::is_positional_selector_schema(input.body()))
                && matches!(first, SchemaBody::Matrix { element, .. } if element.as_ref() == output)
        }
        NativeCollectionPrimitive::MatrixIndexedReplace
        | NativeCollectionPrimitive::MatrixIndexedAdd
        | NativeCollectionPrimitive::MatrixIndexedSubtract
            if is_f64_matrix(first) => {
            let float = SchemaBody::FloatingPoint(mech_core::FloatWidth::W64);
            let values = inputs[1].body();
            let selector = inputs[2].body();
            inputs[0] == *declared_output
                && (values == &float || is_f64_matrix(values))
                && (mech_core::is_positional_selector_schema(selector)
                    || matches!(selector, SchemaBody::Matrix { element, dimensions }
                        if dimensions.len() == 2 && mech_core::is_positional_selector_schema(element)))
        }
        NativeCollectionPrimitive::MatrixIndexedAdd
        | NativeCollectionPrimitive::MatrixIndexedSubtract => false,
        NativeCollectionPrimitive::MatrixIndexedReplace
        | NativeCollectionPrimitive::MatrixCellReplace => {
            is_value_matrix(first)
                && inputs[0] == *declared_output
                && inputs[1].dimension_parameters().is_empty()
                && inputs[2..].iter().all(|input| {
                    input.dimension_parameters().is_empty()
                        && matches!(
                            input.body(),
                            SchemaBody::Index
                                | SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)
                        )
                })
                && matches!(first, SchemaBody::Matrix { element, .. }
                    if element.as_ref() == inputs[1].body())
        }
        NativeCollectionPrimitive::MatrixRangeAccess => {
            let selector = inputs[1].body();
            let positional = mech_core::is_positional_selector_schema(selector)
                || matches!(selector, SchemaBody::Matrix { element, dimensions }
                    if dimensions.len() == 2 && (mech_core::is_positional_selector_schema(element)
                        || element.as_ref() == &SchemaBody::Bool));
            is_shallow_matrix(first)
                && is_shallow_matrix(output)
                && positional
                && matches!((first, output),
                    (SchemaBody::Matrix { element, .. },
                     SchemaBody::Matrix { element: output_element, .. }) if element == output_element)
        }
        NativeCollectionPrimitive::MapReplace => {
            inputs[0] == *declared_output
                && matches!(first, SchemaBody::Map {
                    key, value, cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None },
                } if inputs[2].body() == key.as_ref()
                    && ((super::native_comprehension_lowering::coordinate_word_map(key, value)
                        && inputs[1].body() == value.as_ref())
                        || (super::native_comprehension_lowering::coordinate_set_map(key, value)
                            && matches!((inputs[1].body(), value.as_ref()),
                                (SchemaBody::Set { element: replacement, .. }, SchemaBody::Set { element, .. })
                                    if replacement == element))))
        }
        NativeCollectionPrimitive::MapKeyAccess => {
            matches!(first, SchemaBody::Map { key, value, .. }
                if ((is_shallow_atomic(key) && is_map_payload(value))
                    || super::native_comprehension_lowering::coordinate_map(key, value))
                && inputs[1].body() == key.as_ref() && output == value.as_ref())
        }
        NativeCollectionPrimitive::SetContains | NativeCollectionPrimitive::SetNotContains => {
            output == &SchemaBody::Bool
                && matches!(inputs[1].body(), SchemaBody::Set { element, .. }
                    if ((is_shallow_atomic(first) || super::native_comprehension_lowering::is_u64_pair(first))
                        && element.as_ref() == first)
                        || super::native_comprehension_lowering::accepts_u64_row_key(element, first))
        }
        NativeCollectionPrimitive::SetPack(_) => {
            matches!(output, SchemaBody::Set { element, .. }
                if ((is_u64(element) || super::native_comprehension_lowering::is_u64_pair(element))
                    && inputs.iter().all(|input| input.body() == element.as_ref()))
                    || (super::native_comprehension_lowering::is_u64_row_key(element)
                        && inputs.iter().all(|input| super::native_comprehension_lowering::accepts_u64_row_key(element, input.body()))))
        }
        NativeCollectionPrimitive::SetSize => matches!(first, SchemaBody::Set { .. }) && is_u64(output),
        NativeCollectionPrimitive::SetUnion
        | NativeCollectionPrimitive::SetDifference
        | NativeCollectionPrimitive::SetIntersection => {
            set_algebra_schemas(primitive, inputs, declared_output)
        }
        NativeCollectionPrimitive::SetSubset => {
            output == &SchemaBody::Bool
                && matches!((first, inputs[1].body()),
                    (SchemaBody::Set { element: left, .. }, SchemaBody::Set { element: right, .. })
                        if left == right)
        }
        NativeCollectionPrimitive::StringEqual | NativeCollectionPrimitive::StringNotEqual => {
            first == &SchemaBody::String
                && inputs[1].body() == &SchemaBody::String
                && output == &SchemaBody::Bool
        }
        NativeCollectionPrimitive::StringConcat => {
            first == &SchemaBody::String
                && inputs[1].body() == &SchemaBody::String
                && output == &SchemaBody::String
        }
        NativeCollectionPrimitive::Sum => {
            declared_output.dimension_parameters().is_empty()
                && matches!(first, SchemaBody::Matrix { element, dimensions }
                    if dimensions.len() == 2 && element.as_ref() == output
                        && mech_core::snapshot::numeric_sum_element(element))
        }
        NativeCollectionPrimitive::SumColumns | NativeCollectionPrimitive::SumRows => {
            match (first, output) {
                (
                    SchemaBody::Matrix {
                        element,
                        dimensions,
                    },
                    SchemaBody::Matrix {
                        element: output_element,
                        dimensions: output_dimensions,
                    },
                ) => {
                    let reduced_axis =
                        usize::from(primitive == NativeCollectionPrimitive::SumColumns);
                    dimensions.len() == 2
                        && output_dimensions.len() == 2
                        && element == output_element
                        && crate::resident::numeric::matrix_sum_element_supported(element)
                        && output_dimensions[reduced_axis] == mech_core::DimensionExpr::Constant(1)
                }
                _ => false,
            }
        }
        #[cfg(feature = "sequence_sort")]
        NativeCollectionPrimitive::SequenceValueSortIndices => crate::intrinsics::sequence_sort::value_schemas(first, inputs[1].body(), output),
        #[cfg(feature = "sequence_sort")]
        NativeCollectionPrimitive::TableSortIndices => crate::intrinsics::sequence_sort::table::schemas(first, inputs[1].body(), output),
        #[cfg(feature = "sequence_sort")]
        NativeCollectionPrimitive::SortIndices => {
            matches!(first, SchemaBody::Matrix { element, dimensions }
                if is_u64(element) && dimensions.len() == 2)
                && inputs[1].body() == &SchemaBody::String
                && is_string_matrix(inputs[2].body(), false)
                && inputs[3].body() == &SchemaBody::String
                && matches!(output, SchemaBody::Matrix { element, dimensions }
                    if element.as_ref() == &SchemaBody::Index && dimensions.len() == 2
                    && dimensions[0] == mech_core::DimensionExpr::Constant(1))
        }
        NativeCollectionPrimitive::SelectorRangeInclusive
        | NativeCollectionPrimitive::SelectorRangeExclusive
        | NativeCollectionPrimitive::SelectorRangeIncrementInclusive
        | NativeCollectionPrimitive::SelectorRangeIncrementExclusive => {
            let word = SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64);
            is_matrix(first) && inputs[1].body() == &word
                && inputs[1..].iter().all(|port| port.dimension_parameters().is_empty())
                && inputs[2..].iter().all(|port| mech_core::is_positional_selector_schema(port.body()))
                && matches!(output, SchemaBody::Matrix { element, dimensions }
                    if element.as_ref() == &word && dimensions.len() == 2
                    && dimensions[0] == mech_core::DimensionExpr::Constant(1))
        }
        NativeCollectionPrimitive::RangeExclusive
        | NativeCollectionPrimitive::RangeInclusive
        | NativeCollectionPrimitive::RangeIncrementExclusive
        | NativeCollectionPrimitive::RangeIncrementInclusive => {
            crate::resident::numeric::is_range_snapshot_element(first)
                && inputs.iter().all(|input| input.body() == first)
                && matches!(output, SchemaBody::Matrix { element, dimensions }
                    if element.as_ref() == first && dimensions.len() == 2
                    && dimensions[0] == mech_core::DimensionExpr::Constant(1))
        }
        NativeCollectionPrimitive::StringScalarAccess
        | NativeCollectionPrimitive::StringRangeAccess => {
            let scalar = primitive == NativeCollectionPrimitive::StringScalarAccess;
            let selector = inputs[1].body();
            let selector_supported = match selector {
                SchemaBody::Matrix {
                    element,
                    dimensions,
                } => {
                    dimensions.len() == 2
                        && ((!scalar && element.as_ref() == &SchemaBody::Bool)
                            || mech_core::is_positional_selector_schema(element))
                }
                body => mech_core::is_positional_selector_schema(body),
            };
            first == &SchemaBody::String && output == &SchemaBody::String && selector_supported
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::JoinedLength => first == &SchemaBody::String && is_u64(output),
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::JoinedFirstPosition => {
            first == &SchemaBody::String && inputs[1].body() == first && is_u64(output)
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::TextLines | NativeCollectionPrimitive::TextSplit => {
            first == &SchemaBody::String && is_string_matrix(output, true)
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::TextSplitOnce => {
            inputs.iter().all(|input| input.body() == &SchemaBody::String)
                && crate::intrinsics::text_ops::is_optional_string_pair(output)
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::TextReplace => {
            inputs.iter().all(|input| input.body() == &SchemaBody::String)
                && output == &SchemaBody::String
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::NumberFormatRadix => {
            inputs.iter().all(|input| is_u64(input.body()))
                && output == &SchemaBody::String
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::TextJoin => {
            is_string_matrix(first, false)
                && inputs[1].body() == &SchemaBody::String
                && output == &SchemaBody::String
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::TextJoinLines => {
            first == &SchemaBody::String
                && inputs[1].body() == &SchemaBody::String
                && output == &SchemaBody::String
        }
        #[cfg(feature = "sequence_buffers")]
        kind @ (NativeCollectionPrimitive::SequenceWithCapacity
        | NativeCollectionPrimitive::SequenceReserve
        | NativeCollectionPrimitive::SequenceAppend
        | NativeCollectionPrimitive::SequenceAppendLeBytes
        | NativeCollectionPrimitive::SequenceAppendSublist
        | NativeCollectionPrimitive::SequenceClear) => {
            use crate::intrinsics::sequence_buffers::{self as buffers, Operation as O};
            let operation = match kind {
                NativeCollectionPrimitive::SequenceWithCapacity => O::WithCapacity,
                NativeCollectionPrimitive::SequenceReserve => O::Reserve,
                NativeCollectionPrimitive::SequenceAppend => O::Append,
                NativeCollectionPrimitive::SequenceAppendLeBytes => O::AppendLeBytes,
                NativeCollectionPrimitive::SequenceAppendSublist => O::AppendSublist,
                NativeCollectionPrimitive::SequenceClear => O::Clear,
                _ => unreachable!(),
            };
            buffers::schemas_supported(
                operation,
                &inputs
                    .iter()
                    .map(|schema| schema.body().clone())
                    .collect::<Vec<_>>(),
                output,
            )
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::SequenceLength => {
            (first == &SchemaBody::String || is_matrix(first)) && is_u64(output)
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::NumberParseU64 => {
            first == &SchemaBody::String && crate::intrinsics::pure_text::is_optional_u64(output)
        }
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::TextByteLength => {
            first == &SchemaBody::String && is_u64(output)
        },
        #[cfg(feature = "pure_text")]
        NativeCollectionPrimitive::NumberFormat => {
            crate::intrinsics::pure_text::format_schema_supported(first)
                && is_u64(inputs[1].body())
                && if is_matrix(first) {
                    is_string_matrix(output, false)
                } else {
                    output == &SchemaBody::String
                }
        }
        #[cfg(feature = "map_ops")]
        NativeCollectionPrimitive::StringHistogram => {
            is_string_matrix(first, false) && is_count_map(output)
        }
        #[cfg(feature = "map_ops")]
        NativeCollectionPrimitive::StringMapKeys => {
            is_count_map(first) && is_string_matrix(output, true)
        }
        #[cfg(feature = "map_ops")]
        NativeCollectionPrimitive::StringMapValues => {
            is_count_map(first)
                && matches!(output, SchemaBody::Matrix { element, dimensions }
                if is_u64(element) && dimensions.len() == 2 && dimensions[0] == mech_core::DimensionExpr::Constant(1))
        }
    }
}

fn validate_contract(
    node: NodeId,
    primitive: NativeCollectionPrimitive,
    input_ids: &[SchemaId],
    output_id: SchemaId,
    matrix_output: bool,
    actual: &ResolvedOperationContract,
) -> Result<(), Error> {
    let fail = || {
        unsupported(
            node,
            "collection leaf requires its exact maintained contract",
        )
    };
    let ResolvedOperationContract::Declared(actual) = actual else {
        return Err(fail());
    };
    let expected = mech_core::maintained_operation_contract(
        primitive.name(),
        primitive.arity(),
        matrix_output,
    )
    .ok_or_else(fail)?;
    let inputs = expected
        .inputs
        .resolve(primitive.arity())
        .map_err(|_| fail())?;
    let [output] = actual.outputs.as_ref() else {
        return Err(fail());
    };
    let [expected_output] = expected.outputs.as_ref() else {
        return Err(fail());
    };
    if input_ids.len() != primitive.arity()
        || actual.inputs.len() != inputs.len()
        || actual.interaction != expected.interaction
        || !actual.inputs.iter().zip(inputs.iter()).zip(input_ids).all(
            |((actual, expected), id)| {
                actual.schema == *id
                    && actual.access == expected.access
                    && actual.delivery == expected.delivery
            },
        )
        || output.schema != output_id
        || output.access != expected_output.access
        || output.delivery != expected_output.delivery
        || output.construction != expected_output.construction
        || output.alias != expected_output.alias
        || output.change_detection != expected_output.change_detection
    {
        return Err(fail());
    }
    Ok(())
}

// The shared matrix primitives also support some integer operations. A
// selected IEEE factory always requires the homogeneous f64 specialization,
// both when lowering an artifact and restoring its native image.
fn selected_f64_matrix(
    key: &ResidentOperationKey,
    primitive: NativeCollectionPrimitive,
    inputs: &[Schema],
    output: &Schema,
) -> Result<Option<F64MatrixFactory>, &'static str> {
    let factory = F64MatrixFactory::derive(primitive, inputs, output);
    if crate::resident::numeric::ieee_arithmetic(&key.module_path, &key.operation_name).is_some()
        && !matches!(factory, Some(F64MatrixFactory::Elementwise(_)))
    {
        return Err("IEEE arithmetic requires homogeneous f64 matrix operands and output");
    }
    Ok(factory)
}

fn select_leaf(
    artifact: &ProgramArtifact,
    node: NodeId,
    operation: &OperationReference,
    contract_id: OperationContractId,
    input_ids: &[SchemaId],
    output_id: SchemaId,
    catalog: &FunctionCatalog,
) -> Result<SelectedCollectionLeaf, Error> {
    let entry = catalog
        .resident_factory(&operation.module_path, &operation.operation_name)
        .ok_or(Error::MissingSemanticWitness { node })?;
    let primitive = crate::resident::native_collection_semantics::primitive(entry)
        .ok_or(Error::MissingSemanticWitness { node })?;
    let inputs = input_ids
        .iter()
        .map(|id| schema(artifact, *id))
        .collect::<Result<Box<[_]>, _>>()?;
    let output = schema(artifact, output_id)?;
    // These are branches of the SAME maintained access factories, not new
    // kernels. Specialize only after private factory provenance is established;
    // the exact selected schemas/arity/contract still have to validate below.
    let primitive = image::specialize_primitive(primitive, &inputs, &output);
    if !validate_schemas(primitive, &inputs, &output) {
        return Err(Error::WitnessTypeMismatch { node });
    }
    let contract = artifact
        .contracts()
        .get(contract_id)
        .ok_or(Error::InvalidBinding { node: Some(node) })?;
    validate_contract(
        node,
        primitive,
        input_ids,
        output_id,
        is_matrix(output.body()),
        contract,
    )?;
    Ok(SelectedCollectionLeaf {
        primitive,
        f64_matrix: selected_f64_matrix(entry.key(), primitive, &inputs, &output)
            .map_err(|_| Error::WitnessTypeMismatch { node })?,
        implementation_memory: entry.implementation_memory(),
        metadata: Arc::new(SelectedCollectionMetadata {
            selected_key: entry.key().clone(),
            inputs,
            output,
            contract: contract.clone(),
        }),
    })
}

/// Inspect one actual root operation. This does not claim any other program
/// node is supported, scheduled or executable by a native backend.
pub fn native_collection_operation_template(
    artifact: &ProgramArtifact,
    node: NodeId,
    catalog: &FunctionCatalog,
) -> Result<NativeCollectionOperationTemplate, Error> {
    let declaration = artifact
        .nodes()
        .get(node.get() as usize)
        .filter(|declaration| declaration.node == node)
        .ok_or(Error::InvalidBinding { node: Some(node) })?;
    let ExecutableNodeBody::Operation(operation) = &declaration.body else {
        return Err(unsupported(
            node,
            "collection template requires an operation, not control",
        ));
    };
    if operation.requirement.is_some() {
        return Err(unsupported(
            node,
            "resource operation is not a pure collection leaf",
        ));
    }
    let sources = node_inputs(artifact, node)?;
    let input_ids = sources
        .iter()
        .map(|source| source_schema_id(artifact, *source))
        .collect::<Result<Vec<_>, _>>()?;
    let target = node_output_slot(artifact, node)?;
    let output_id = artifact
        .slots()
        .get(target.get() as usize)
        .ok_or(Error::InvalidBinding { node: Some(node) })?
        .schema;
    let leaf = select_leaf(
        artifact,
        node,
        &operation.operation,
        operation.contract,
        &input_ids,
        output_id,
        catalog,
    )?;
    Ok(NativeCollectionOperationTemplate {
        revision: artifact.revision(),
        node,
        target,
        sources: sources.into_boxed_slice(),
        leaf,
    })
}

enum LexicalScope<'a> {
    Block(&'a crate::ControlBlock),
    Comprehension(&'a crate::ComprehensionDeclaration, Vec<SchemaId>),
}

fn push_match<'a>(declaration: &'a crate::MatchDeclaration, pending: &mut Vec<LexicalScope<'a>>) {
    for arm in declaration.arms.iter().rev() {
        pending.push(LexicalScope::Block(&arm.body));
        if let Some(guard) = &arm.guard {
            pending.push(LexicalScope::Block(guard));
        }
    }
}
fn push_children<'a>(
    body: &'a crate::ControlOperationBody,
    inputs: Vec<SchemaId>,
    pending: &mut Vec<LexicalScope<'a>>,
) {
    match body {
        crate::ControlOperationBody::Match(declaration) => push_match(declaration, pending),
        crate::ControlOperationBody::Iteration(declaration) => {
            pending.push(LexicalScope::Block(&declaration.body))
        }
        crate::ControlOperationBody::Comprehension(declaration) => {
            pending.push(LexicalScope::Comprehension(declaration, inputs))
        }
        // These are execution boundaries, not new lexical declarations. In
        // particular, metadata traversal must never follow a Recur back-edge.
        crate::ControlOperationBody::Operation { .. }
        | crate::ControlOperationBody::Recur(_)
        | crate::ControlOperationBody::Suspend
        | crate::ControlOperationBody::Assert
        | crate::ControlOperationBody::RequireCurrent(_)
        | crate::ControlOperationBody::Publish => {}
    }
}

fn control_source_schema(
    artifact: &ProgramArtifact,
    owner: NodeId,
    block: &crate::ControlBlock,
    before: u32,
    value: crate::ControlValue,
) -> Result<SchemaId, Error> {
    let fail = || Error::InvalidBinding { node: Some(owner) };
    match value {
        crate::ControlValue::Constant(id) => {
            source_schema_id(artifact, ArtifactSource::Constant(id))
        }
        crate::ControlValue::Parameter {
            block: actual,
            ordinal,
        } if actual == block.id => block
            .parameters
            .get(usize::from(ordinal))
            .map(|parameter| parameter.schema)
            .ok_or_else(fail),
        crate::ControlValue::Local {
            block: actual,
            node,
        } if actual == block.id && node < before => block
            .operations
            .get(node as usize)
            .filter(|operation| operation.node == node)
            .map(|operation| operation.schema)
            .ok_or_else(fail),
        _ => Err(fail()),
    }
}

fn comprehension_source_schema(
    artifact: &ProgramArtifact,
    owner: NodeId,
    inputs: &[SchemaId],
    locals: &std::collections::BTreeMap<u32, SchemaId>,
    value: crate::ComprehensionValue,
) -> Result<SchemaId, Error> {
    let fail = || Error::InvalidBinding { node: Some(owner) };
    match value {
        crate::ComprehensionValue::Constant(id) => {
            source_schema_id(artifact, ArtifactSource::Constant(id))
        }
        crate::ComprehensionValue::Input(ordinal) => {
            inputs.get(usize::from(ordinal)).copied().ok_or_else(fail)
        }
        crate::ComprehensionValue::Local(local) => locals.get(&local).copied().ok_or_else(fail),
    }
}

fn bind_pattern_schemas(
    owner: NodeId,
    pattern: &crate::CollectionPattern,
    locals: &mut std::collections::BTreeMap<u32, SchemaId>,
) -> Result<(), Error> {
    let mut pending = vec![pattern];
    while let Some(pattern) = pending.pop() {
        match pattern {
            crate::CollectionPattern::Bind { local, schema } => {
                if locals.insert(*local, *schema).is_some() {
                    return Err(Error::InvalidBinding { node: Some(owner) });
                }
            }
            crate::CollectionPattern::Enum { payload, .. } => {
                if let Some(payload) = payload {
                    pending.push(payload);
                }
            }
            crate::CollectionPattern::Tuple(items) => pending.extend(items.iter()),
            crate::CollectionPattern::Array {
                prefix,
                rest,
                suffix,
            } => {
                pending.extend(prefix.iter());
                if let Some(rest) = rest {
                    pending.push(rest);
                }
                pending.extend(suffix.iter());
            }
            crate::CollectionPattern::Wildcard | crate::CollectionPattern::Equal(_) => {}
        }
    }
    Ok(())
}

/// Select a leaf at its genuine lexical site. Immutable descriptive sites are
/// indexed once per artifact owner; selection still checks the actual catalog
/// and contracts on every call. No guard, generator, pattern, loop, recursive
/// call, binder or kernel executes here. Full native CFG/current-visit and
/// NativeHost storage/work proof remain mandatory at later compiler stages.
pub fn native_collection_lexical_template(
    artifact: &ProgramArtifact,
    owner: NodeId,
    block_id: crate::ControlBlockId,
    local: u32,
    catalog: &FunctionCatalog,
) -> Result<NativeCollectionLexicalTemplate, Error> {
    artifact
        .collection_lexical_cache()
        .select(artifact, owner, block_id, local, catalog)
}

#[cfg(all(test, feature = "pure_text"))]
mod tests {
    use super::*;
    use mech_core::{
        AccessMode, AliasPolicy, ChangeDetectionPolicy, DeclaredOperationContract, DeliveryMode,
        ExternalInteraction, OutputConstruction, ResolvedInputPort, ResolvedOutputPort, ShapeRule,
    };

    #[test]
    fn ieee_matrix_templates_exclude_integer_and_mixed_arithmetic() {
        use NativeCollectionPrimitive::*;
        let matrix = |element| {
            mech_core::SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::Matrix {
                    element: Box::new(element),
                    dimensions: vec![mech_core::DimensionExpr::Constant(2); 2].into_boxed_slice(),
                },
            }
            .finalize()
            .unwrap()
        };
        let floats = matrix(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64));
        let words = matrix(SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64));
        let integers = [words.clone(), words.clone()];
        let key = |module: &str, name: &str| {
            ResidentOperationKey::new(Box::new([module.to_owned()]), name.to_owned()).unwrap()
        };
        for (name, primitive) in [
            ("ieee-add", MatrixAdd),
            ("ieee-sub", MatrixSubtract),
            ("ieee-mul", MatrixMultiply),
            ("ieee-div", MatrixDivide),
        ] {
            let ieee = key("core", name);
            let select = |inputs: &[Schema], out: &Schema| {
                selected_f64_matrix(&ieee, primitive, inputs, out)
            };
            assert!(
                select(&[floats.clone(), floats.clone()], &floats)
                    .unwrap()
                    .is_some()
            );
            assert!(select(&integers, &words).is_err());
            assert!(select(&[floats.clone(), words.clone()], &floats).is_err());
        }
        // The original integer matrix primitive keeps its own selection route.
        assert_eq!(
            selected_f64_matrix(&key("math", "add"), MatrixAdd, &integers, &words),
            Ok(None)
        );
    }

    #[test]
    fn collection_templates_require_exact_ports_effects_shapes_alias_and_change_contracts() {
        let input = SchemaId::new(0);
        let output = SchemaId::new(1);
        let node = NodeId::new(7);
        let original = ResolvedOperationContract::Declared(DeclaredOperationContract {
            inputs: Box::new([ResolvedInputPort {
                schema: input,
                access: AccessMode::Read,
                delivery: DeliveryMode::Signal,
            }]),
            outputs: Box::new([ResolvedOutputPort {
                schema: output,
                access: AccessMode::Write,
                delivery: DeliveryMode::Signal,
                construction: OutputConstruction::FullWrite {
                    shape: ShapeRule::Declared,
                },
                alias: AliasPolicy::NoAlias,
                change_detection: ChangeDetectionPolicy::ExactScalar,
            }]),
            interaction: ExternalInteraction::Pure,
        });
        validate_contract(
            node,
            NativeCollectionPrimitive::SequenceLength,
            &[input],
            output,
            false,
            &original,
        )
        .unwrap();
        for mutation in 0..13 {
            let mut changed = original.clone();
            let ResolvedOperationContract::Declared(contract) = &mut changed else {
                unreachable!()
            };
            match mutation {
                0 => contract.inputs[0].schema = output,
                1 => contract.inputs[0].access = AccessMode::ReadWrite,
                2 => contract.outputs[0].schema = input,
                3 => contract.outputs[0].alias = AliasPolicy::MayAlias { input: 0 },
                4 => contract.outputs[0].change_detection = ChangeDetectionPolicy::KernelReported,
                5 => {
                    contract.outputs[0].construction = OutputConstruction::FullWrite {
                        shape: ShapeRule::SameAsInput { input: 0 },
                    }
                }
                6 => contract.inputs[0].delivery = DeliveryMode::Stream,
                7 => contract.outputs[0].delivery = DeliveryMode::Future,
                8 => {
                    contract.interaction =
                        ExternalInteraction::Observation(mech_core::ObservationContract {
                            replay: mech_core::ObservationReplayPolicy::CaptureAsInputFact,
                        })
                }
                9 => {
                    contract.interaction = ExternalInteraction::Effect(mech_core::EffectContract {
                        delivery: mech_core::EffectDeliveryPolicy::AtMostOnce,
                        idempotency: mech_core::IdempotencyRequirement::NotRequired,
                    })
                }
                10 => contract.outputs[0].access = AccessMode::ReadWrite,
                11 => {
                    contract.outputs =
                        Box::new([contract.outputs[0].clone(), contract.outputs[0].clone()])
                }
                12 => {
                    contract.interaction = ExternalInteraction::TransactionalExternal(
                        mech_core::TransactionalExternalContract {
                            protocol: mech_core::TransactionalEffectProtocol::PrepareCommit,
                        },
                    )
                }
                _ => unreachable!(),
            }
            assert!(
                validate_contract(
                    node,
                    NativeCollectionPrimitive::SequenceLength,
                    &[input],
                    output,
                    false,
                    &changed
                )
                .is_err()
            );
        }
        assert!(
            validate_contract(
                node,
                NativeCollectionPrimitive::SequenceLength,
                &[],
                output,
                false,
                &original
            )
            .is_err()
        );
    }

    #[cfg(feature = "convert")]
    #[test]
    fn fixed_record_row_conversion_requires_unchanged_cells_and_free_axes() {
        use mech_core::{
            DimensionExpr::{Constant, Parameter},
            DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
            DimensionParameterOrigin, IntegerWidth, SchemaDraft, SchemaField,
        };
        let field = |width| {
            SchemaBody::Record(Box::new([SchemaField {
                name: "offset".into(),
                schema: SchemaBody::UnsignedInteger(width),
            }]))
        };
        let matrix = |element, axes: [mech_core::DimensionExpr; 2], n: u32, bound: Option<u64>| {
            SchemaDraft {
                dimension_parameters: (0..n)
                    .map(|i| DimensionParameterDeclaration {
                        id: DimensionParameterId::new(i),
                        origin: DimensionParameterOrigin::Inferred,
                        lifetime: DimensionLifetime::Turn,
                        lower_bound: Constant(0),
                        upper_bound: bound.map(Constant),
                    })
                    .collect(),
                body: SchemaBody::Matrix {
                    element: Box::new(element),
                    dimensions: Box::new(axes),
                },
            }
            .finalize()
            .unwrap()
        };
        let original = || field(IntegerWidth::W16);
        let row = matrix(original(), [Constant(1), Constant(3)], 0, None);
        let open = [
            Parameter(DimensionParameterId::new(0)),
            Parameter(DimensionParameterId::new(1)),
        ];
        let free = matrix(original(), open.clone(), 2, None);
        let accepts = |input: &Schema, output: &Schema| {
            validate_schemas(
                NativeCollectionPrimitive::MatrixConversion,
                std::slice::from_ref(input),
                output,
            )
        };
        let columns = [Constant(1), open[0].clone()];
        let open_row = matrix(original(), columns.clone(), 1, None);
        assert!(accepts(&row, &free));
        assert!(accepts(&row, &open_row));
        assert!(!accepts(&free, &row));
        assert!(!accepts(&open_row, &row));
        assert!(!accepts(
            &row,
            &matrix(original(), columns.clone(), 1, Some(2))
        ));
        assert!(!accepts(
            &row,
            &matrix(field(IntegerWidth::W32), columns, 1, None)
        ));
        assert!(!accepts(
            &row,
            &matrix(original(), [Constant(2), open[0].clone()], 1, None)
        ));
        assert!(!accepts(
            &matrix(original(), [Constant(2), Constant(3)], 0, None),
            &open_row
        ));
        assert!(!accepts(
            &row,
            &matrix(field(IntegerWidth::W32), open.clone(), 2, None)
        ));
        assert!(!accepts(
            &row,
            &matrix(original(), open.clone(), 2, Some(2))
        ));
        assert!(!accepts(
            &row,
            &matrix(original(), [open[0].clone(), open[0].clone()], 1, None)
        ));
        assert!(!accepts(
            &matrix(original(), [Constant(2), Constant(3)], 0, None),
            &free
        ));
    }

    #[test]
    fn string_and_matrix_range_templates_require_exact_shallow_schema_relations() {
        let schema = |body| {
            mech_core::SchemaDraft {
                dimension_parameters: Box::new([]),
                body,
            }
            .finalize()
            .unwrap()
        };
        let matrix = |body| {
            schema(SchemaBody::Matrix {
                element: Box::new(body),
                dimensions: Box::new([
                    mech_core::DimensionExpr::Constant(1),
                    mech_core::DimensionExpr::Constant(3),
                ]),
            })
        };
        let text = schema(SchemaBody::String);
        let boolean = schema(SchemaBody::Bool);
        let strings = matrix(SchemaBody::String);
        for predicate in [
            NativeCollectionPrimitive::StringEqual,
            NativeCollectionPrimitive::StringNotEqual,
        ] {
            assert!(validate_schemas(
                predicate,
                &[text.clone(), text.clone()],
                &boolean
            ));
            assert!(!validate_schemas(
                predicate,
                &[strings.clone(), text.clone()],
                &boolean
            ));
            assert!(!validate_schemas(
                predicate,
                &[text.clone(), boolean.clone()],
                &boolean
            ));
            assert!(!validate_schemas(
                predicate,
                &[text.clone(), text.clone()],
                &text
            ));
        }
        assert!(validate_schemas(
            NativeCollectionPrimitive::StringConcat,
            &[text.clone(), text.clone()],
            &text
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::StringConcat,
            &[text.clone(), text.clone()],
            &strings
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::StringConcat,
            &[text, boolean.clone()],
            &strings
        ));
        let indices = matrix(SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64));
        let mask = matrix(SchemaBody::Bool);
        let gather = NativeCollectionPrimitive::MatrixRangeAccess;
        assert!(validate_schemas(
            gather,
            &[strings.clone(), indices.clone()],
            &strings
        ));
        assert!(validate_schemas(gather, &[strings.clone(), mask], &strings));
        assert!(!validate_schemas(
            gather,
            &[strings.clone(), boolean],
            &strings
        ));
        assert!(!validate_schemas(
            gather,
            &[strings.clone(), indices.clone()],
            &indices
        ));
        assert!(!validate_schemas(
            gather,
            &[strings.clone(), strings.clone()],
            &strings
        ));
        let nested = matrix(SchemaBody::Tuple(Box::new([SchemaBody::String])));
        assert!(!validate_schemas(
            gather,
            &[nested.clone(), indices],
            &nested
        ));
    }

    #[test]
    fn floating_matrix_templates_preserve_width_and_exclude_mixed_arithmetic() {
        use NativeCollectionPrimitive as P;
        use mech_core::FloatWidth::{W32, W64};
        let matrix = |width| mech_core::SchemaDraft {
            dimension_parameters: Box::new([]),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::FloatingPoint(width)),
                dimensions: Box::new([mech_core::DimensionExpr::Constant(2), mech_core::DimensionExpr::Constant(2)]),
            },
        }.finalize().unwrap();
        let single = matrix(W32);
        let double = matrix(W64);
        for op in [P::MatrixTranspose, P::F64Math(crate::native_scalar::NativeF64Math::Exp)] {
            assert!(validate_schemas(op, std::slice::from_ref(&single), &single));
            assert!(!validate_schemas(op, std::slice::from_ref(&single), &double));
        }
        for op in [P::MatrixMatmul, P::MatrixSubtract, P::MatrixDivide] {
            let inputs = [single.clone(), single.clone()];
            assert!(validate_schemas(op, &inputs, &single));
            assert!(F64MatrixFactory::derive(op, &inputs, &single).is_none());
            assert!(!validate_schemas(op, &inputs, &double));
            assert!(!validate_schemas(op, &[single.clone(), double.clone()], &single));
        }
    }

    #[test]
    fn reduction_templates_require_rank_two_identical_numeric_elements_and_reduced_axes() {
        let schema = |body| {
            mech_core::SchemaDraft {
                dimension_parameters: Box::new([]),
                body,
            }
            .finalize()
            .unwrap()
        };
        let matrix = |body, rows, columns| {
            schema(SchemaBody::Matrix {
                element: Box::new(body),
                dimensions: Box::new([
                    mech_core::DimensionExpr::Constant(rows),
                    mech_core::DimensionExpr::Constant(columns),
                ]),
            })
        };
        let u64_body = SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64);
        let source = matrix(u64_body.clone(), 2, 3);
        let column = matrix(u64_body.clone(), 2, 1);
        let row = matrix(u64_body.clone(), 1, 3);
        assert!(validate_schemas(
            NativeCollectionPrimitive::SumColumns,
            &[source.clone()],
            &column
        ));
        assert!(validate_schemas(
            NativeCollectionPrimitive::SumRows,
            &[source.clone()],
            &row
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SumColumns,
            &[source.clone()],
            &row
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SumRows,
            &[source.clone()],
            &column
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SumColumns,
            &[source],
            &matrix(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64), 2, 1)
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SumRows,
            &[matrix(SchemaBody::String, 2, 3)],
            &matrix(SchemaBody::String, 1, 3)
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SumRows,
            &[schema(u64_body.clone())],
            &matrix(u64_body, 1, 3)
        ));
    }

    #[cfg(feature = "sequence_sort")]
    #[test]
    fn word_column_gathers_preserve_the_source_kind_and_selector_width() {
        use mech_core::DimensionExpr::Constant;
        let matrix = |element, height, width| {
            mech_core::SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::Matrix {
                    element: Box::new(element),
                    dimensions: Box::new([Constant(height), Constant(width)]),
                },
            }
            .finalize()
            .unwrap()
        };
        let word = SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64);
        let valid = |values, indices, result| {
            validate_schemas(
                NativeCollectionPrimitive::MatrixColumns,
                &[values, indices],
                &result,
            )
        };
        let row = || matrix(word.clone(), 1, 5);
        let indices = || matrix(SchemaBody::Index, 1, 3);
        let result = || matrix(word.clone(), 1, 3);
        assert!(valid(row(), indices(), result()));
        assert!(valid(indices(), result(), indices()));
        assert!(!valid(row(), indices(), indices()));
        assert!(!valid(row(), indices(), row()));
        assert!(!valid(matrix(word.clone(), 2, 5), indices(), result()));
        assert!(!valid(row(), matrix(SchemaBody::Bool, 1, 3), result()));
        assert!(!valid(row(), matrix(SchemaBody::Index, 3, 1), result()));
        assert!(!valid(row(), indices(), matrix(word.clone(), 3, 1)));
        let floats = |cols| {
            matrix(
                SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
                2,
                cols,
            )
        };
        assert!(valid(floats(5), indices(), floats(3)));
        assert!(!valid(floats(5), indices(), result()));
        assert!(!valid(row(), indices(), floats(3)));
    }

    #[test]
    fn sort_templates_require_four_exact_ports_and_one_based_index_row_output() {
        let schema = |body| {
            mech_core::SchemaDraft {
                dimension_parameters: Box::new([]),
                body,
            }
            .finalize()
            .unwrap()
        };
        let matrix = |body, rows, columns| {
            schema(SchemaBody::Matrix {
                element: Box::new(body),
                dimensions: Box::new([
                    mech_core::DimensionExpr::Constant(rows),
                    mech_core::DimensionExpr::Constant(columns),
                ]),
            })
        };
        let text = schema(SchemaBody::String);
        let primary = matrix(
            SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64),
            1,
            3,
        );
        let secondary = matrix(SchemaBody::String, 1, 3);
        let output = matrix(SchemaBody::Index, 1, 3);
        let ports = [primary, text.clone(), secondary.clone(), text];
        assert!(validate_schemas(
            NativeCollectionPrimitive::SortIndices,
            &ports,
            &output
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SortIndices,
            &ports[..3],
            &output
        ));
        for ordinal in 0..4 {
            let mut wrong = ports.clone();
            wrong[ordinal] = schema(SchemaBody::Bool);
            assert!(!validate_schemas(
                NativeCollectionPrimitive::SortIndices,
                &wrong,
                &output
            ));
        }
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SortIndices,
            &ports,
            &secondary
        ));
        assert!(!validate_schemas(
            NativeCollectionPrimitive::SortIndices,
            &ports,
            &matrix(SchemaBody::Index, 3, 1)
        ));
    }

    #[test]
    fn set_witness_uses_the_current_count_without_erasing_the_operation_bound() {
        use mech_core::{
            CardinalitySpec::{Dynamic, Exact},
            DimensionExpr::{Add, Constant, Parameter},
            DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
            DimensionParameterOrigin, IntegerWidth, SchemaDraft,
        };
        use NativeCollectionPrimitive::{SetDifference, SetIntersection, SetUnion};
        let param = |i| Parameter(DimensionParameterId::new(i));
        let set = |n: u32, cardinality| SchemaDraft {
            dimension_parameters: (0..n).map(|i| DimensionParameterDeclaration {
                id: DimensionParameterId::new(i),
                origin: DimensionParameterOrigin::Inferred,
                lifetime: DimensionLifetime::Turn,
                lower_bound: Constant(0),
                upper_bound: None,
            }).collect(),
            body: SchemaBody::Set {
                element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
                cardinality,
            },
        }.finalize().unwrap();
        let merged = set(2, Dynamic { upper_bound: Some(Add(Box::new([param(0), param(1)]))) });
        let prefix = set(1, Exact(param(0)));
        let difference = set(1, Dynamic { upper_bound: Some(param(0)) });
        let inputs = [merged.clone(), prefix];
        assert!(validate_schemas(SetDifference, &inputs, &difference));
        assert!(validate_schemas(SetUnion, &inputs, &merged));
        assert!(!validate_schemas(SetIntersection, &inputs, &difference));
        assert!(!validate_schemas(SetUnion, &inputs, &difference));
        assert!(!validate_schemas(SetDifference, &inputs, &merged));
        let too_small = set(0, Dynamic { upper_bound: Some(Constant(1)) });
        assert!(!validate_schemas(SetDifference, &inputs, &too_small));
        assert!(!validate_schemas(SetDifference, &inputs, &set(0, Exact(Constant(1)))));
    }

    #[test]
    fn collection_templates_check_schema_relations_without_live_values_or_layout_guesses() {
        let schema = |body| {
            mech_core::SchemaDraft {
                dimension_parameters: Box::new([]),
                body,
            }
            .finalize()
            .unwrap()
        };
        let u64_body = SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64);
        let text = schema(SchemaBody::String);
        let integer = schema(u64_body.clone());
        let boolean = schema(SchemaBody::Bool);
        let matrix = |element, rows| {
            schema(SchemaBody::Matrix {
                element: Box::new(element),
                dimensions: Box::new([
                    mech_core::DimensionExpr::Constant(rows),
                    mech_core::DimensionExpr::Constant(2),
                ]),
            })
        };
        let strings = matrix(SchemaBody::String, 1);
        let integers = matrix(u64_body.clone(), 1);
        let two_rows = matrix(SchemaBody::String, 2);
        use NativeCollectionPrimitive::*;
        assert!(validate_schemas(TextLines, &[text.clone()], &strings));
        assert!(!validate_schemas(TextLines, &[text.clone()], &two_rows));
        assert!(!validate_schemas(TextLines, &[integer.clone()], &strings));
        assert!(validate_schemas(
            TextJoin,
            &[strings.clone(), text.clone()],
            &text
        ));
        assert!(!validate_schemas(
            TextJoin,
            &[strings.clone(), integer.clone()],
            &text
        ));
        assert!(!validate_schemas(
            TextJoin,
            &[integers.clone(), text.clone()],
            &text
        ));
        assert!(validate_schemas(SequenceLength, &[text.clone()], &integer));
        assert!(validate_schemas(
            SequenceLength,
            &[integers.clone()],
            &integer
        ));
        assert!(!validate_schemas(
            SequenceLength,
            &[integer.clone()],
            &integer
        ));
        assert!(!validate_schemas(SequenceLength, &[text.clone()], &boolean));
        let optional_word = schema(SchemaBody::Option(Box::new(u64_body.clone())));
        assert!(validate_schemas(NumberParseU64, std::slice::from_ref(&text), &optional_word));
        assert!(!validate_schemas(NumberParseU64, std::slice::from_ref(&text), &integer));
        assert!(!validate_schemas(
            NumberParseU64,
            std::slice::from_ref(&strings),
            &integer
        ));
        assert!(!validate_schemas(
            NumberParseU64,
            std::slice::from_ref(&text),
            &boolean
        ));
        assert!(validate_schemas(
            NumberFormat,
            &[integer.clone(), integer.clone()],
            &text
        ));
        assert!(validate_schemas(
            NumberFormat,
            &[integers.clone(), integer.clone()],
            &strings
        ));
        assert!(!validate_schemas(
            NumberFormat,
            &[integers.clone(), integer.clone()],
            &text
        ));
        assert!(!validate_schemas(
            NumberFormat,
            &[integer.clone(), boolean],
            &text
        ));
        assert!(!validate_schemas(
            NumberFormat,
            &[text.clone(), integer],
            &text
        ));
        #[cfg(feature = "map_ops")]
        {
            let count_map = schema(SchemaBody::Map {
                key: Box::new(SchemaBody::String),
                value: Box::new(u64_body),
                cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None },
            });
            assert!(validate_schemas(
                StringHistogram,
                &[strings.clone()],
                &count_map
            ));
            assert!(!validate_schemas(
                StringHistogram,
                &[integers.clone()],
                &count_map
            ));
            assert!(validate_schemas(
                StringMapKeys,
                &[count_map.clone()],
                &strings
            ));
            assert!(!validate_schemas(
                StringMapKeys,
                &[count_map.clone()],
                &integers
            ));
            assert!(!validate_schemas(
                StringMapKeys,
                &[count_map.clone()],
                &two_rows
            ));
            assert!(validate_schemas(StringMapValues, &[count_map], &integers));
        }
    }
}
