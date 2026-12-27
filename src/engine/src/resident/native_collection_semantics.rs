//! Private registration evidence for maintained canonical collection leaves.
//!
//! The public opcode is descriptive, not authority. Only this module owns the
//! concrete witness, and every attachment below names the actual maintained
//! factory. Public factory semantic/cost replacements clear that attachment.
use mech_core::{
    FunctionCatalogBuilder, ImplementationMemoryClass, MResult, ResidentKernelFactory,
    ResidentKernelFactoryEntry, ResidentOperationKey,
};
#[cfg(any(feature = "native-artifact", feature = "pure_text"))]
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum NativeCollectionPrimitive {
    CompositePack(usize),
    MatrixHorizontal(usize),
    MatrixVertical(usize),
    MatrixTranspose,
    MatrixMatmul,
    MatrixDot,
    MatrixSolve,
    MatrixRows,
    MatrixColumns,
    MatrixCoordinateIndices,
    MatrixIndexedAdd,
    MatrixIndexedSubtract,
    MatrixAdd,
    MatrixSubtract,
    MatrixMultiply,
    MatrixDivide,
    MatrixSqrt,
    F64Power,
    EnumPack,
    RangeExclusive,
    RangeInclusive,
    RangeIncrementExclusive,
    RangeIncrementInclusive,
    SelectorRangeInclusive,
    SelectorRangeExclusive,
    SelectorRangeIncrementInclusive,
    SelectorRangeIncrementExclusive,
    StringScalarAccess,
    #[cfg(feature = "native-artifact")]
    MatrixScalarAccess,
    #[cfg(feature = "native-artifact")]
    MatrixCellAccess,
    #[cfg(feature = "native-artifact")]
    TupleScalarProjection,
    RecordFieldAccess,
    #[cfg(feature = "native-artifact")]
    MatrixRangeAccess,
    MatrixIndexedReplace,
    MatrixCellReplace,
    #[cfg(feature = "native-artifact")]
    MapKeyAccess,
    SetContains,
    SetNotContains,
    SetUnion,
    SetDifference,
    StringEqual,
    StringNotEqual,
    StringConcat,
    Sum,
    SumColumns,
    SumRows,
    #[cfg(feature = "sequence_sort")]
    SortIndices,
    #[cfg(feature = "sequence_buffers")]
    SequenceWithCapacity,
    #[cfg(feature = "sequence_buffers")]
    SequenceReserve,
    #[cfg(feature = "sequence_buffers")]
    SequenceAppend,
    #[cfg(feature = "sequence_buffers")]
    SequenceAppendLeBytes,
    #[cfg(feature = "sequence_buffers")]
    SequenceAppendSublist,
    #[cfg(feature = "sequence_buffers")]
    SequenceClear,
    StringRangeAccess,
    #[cfg(feature = "native-artifact")]
    StringAllAccess,
    #[cfg(feature = "convert")]
    MatrixConversion,
    #[cfg(all(feature = "convert", feature = "native-artifact"))]
    UnsignedWordConversion,
    #[cfg(feature = "convert")]
    MatrixToSetConversion,
    #[cfg(feature = "convert")]
    MatrixToMapConversion,
    #[cfg(all(
        feature = "convert",
        feature = "pure_text",
        feature = "native-artifact"
    ))]
    GraphemeSetConversion,
    #[cfg(feature = "pure_text")]
    TextLines,
    #[cfg(feature = "pure_text")]
    TextSplit,
    #[cfg(feature = "pure_text")]
    TextReplace,
    #[cfg(feature = "pure_text")]
    NumberFormatRadix,
    #[cfg(feature = "pure_text")]
    TextJoin,
    #[cfg(all(feature = "pure_text", feature = "native-artifact"))]
    TextJoinLines,
    #[cfg(feature = "pure_text")]
    SequenceLength,
    #[cfg(feature = "pure_text")]
    NumberFormat,
    #[cfg(feature = "map_ops")]
    MapNew,
    #[cfg(feature = "map_ops")]
    MapInsert,
    #[cfg(feature = "map_ops")]
    MapContainsKey,
    #[cfg(feature = "map_ops")]
    StringHistogram,
    #[cfg(feature = "map_ops")]
    StringMapKeys,
    #[cfg(feature = "map_ops")]
    StringMapValues,
    #[cfg(feature = "native-artifact")]
    F64Math(crate::native_scalar::NativeF64Math),
    #[cfg(feature = "pure_text")]
    NumberParseU64,
    #[cfg(all(feature = "convert", feature = "native-artifact"))]
    OptionalU64Conversion,
    #[cfg(all(feature = "convert", feature = "native-artifact"))]
    OptionalI64Conversion,
    #[cfg(all(feature = "convert", feature = "native-artifact"))]
    OptionalF64Conversion,
    #[cfg(feature = "sequence_sort")]
    TableSortIndices,
    #[cfg(all(feature = "sequence_sort", feature = "native-artifact"))]
    SequenceValueSortIndices,
    #[cfg(all(feature = "convert", feature = "native-artifact"))]
    ScalarTextConversion,
    #[cfg(feature = "pure_text")]
    JoinedLength,
    #[cfg(feature = "pure_text")]
    JoinedFirstPosition,
    #[cfg(all(feature = "convert", feature = "pure_text"))]
    JoinedGraphemeSetConversion,
    #[cfg(feature = "pure_text")]
    TextSplitOnce,
    SetSize,
    SetIntersection,
    SetSubset,
    SetPack(usize),
    #[cfg(feature = "native-artifact")]
    MatrixEqual,
    #[cfg(feature = "pure_text")]
    TextByteLength,
    MapReplace,
    #[cfg(all(feature = "convert", feature = "native-artifact"))]
    SetExtentConversion,
    MatrixRequireFinite,
    MatrixRequireWhole,
}

// The complete catalog and the selected linked catalog install the same
// declarations. Each declaration references only its own actual binder.
pub mod linkage_factories {
    use super::*;
    use crate::resident::native_factory_linkage::NativeLinkedFactory;

    macro_rules! factory {
        ($token:ident, $module:expr, $name:literal, $memory:expr, $binder:expr, $primitive:expr) => {
            factory!(@features $token, &["pure_text"], $module, $name, $memory, $binder, $primitive);
        };
        (@features $token:ident, $features:expr, $module:expr, $name:literal, $memory:expr, $binder:expr, $primitive:expr) => {
            pub const $token: NativeLinkedFactory = NativeLinkedFactory::new(
                concat!("mech_engine::linked_factories::", stringify!($token)),
                $features,
                || super::make_entry($module, $name, $memory, $binder, $primitive, &$token),
            );
        };
    }
    use ImplementationMemoryClass::{CanonicalFinalize, NoAdditionalScratch};

    factory!(
        CORE_COMPOSITE_PACK,
        &["core"],
        "composite-pack",
        CanonicalFinalize,
        super::super::composite::bind_composite_pack,
        NativeCollectionPrimitive::CompositePack(0)
    );
    factory!(
        NUMERIC_MATRIX_HORZCAT,
        &["matrix"],
        "horzcat",
        CanonicalFinalize,
        super::super::numeric::bind_horizontal,
        NativeCollectionPrimitive::MatrixHorizontal(0)
    );
    factory!(
        NUMERIC_MATRIX_VERTCAT,
        &["matrix"],
        "vertcat",
        CanonicalFinalize,
        super::super::numeric::bind_vertical,
        NativeCollectionPrimitive::MatrixVertical(0)
    );
    factory!(
        CORE_ENUM_PACK,
        &["core"],
        "enum-pack",
        CanonicalFinalize,
        super::super::composite::bind_enum_pack,
        NativeCollectionPrimitive::EnumPack
    );
    factory!(
        RANGE_EXCLUSIVE,
        &["range"],
        "exclusive",
        NoAdditionalScratch,
        super::super::numeric::bind_range_exclusive,
        NativeCollectionPrimitive::RangeExclusive
    );
    factory!(
        RANGE_INCLUSIVE,
        &["range"],
        "inclusive",
        NoAdditionalScratch,
        super::super::numeric::bind_range_inclusive,
        NativeCollectionPrimitive::RangeInclusive
    );
    factory!(
        RANGE_EXCLUSIVE_INCREMENT,
        &["range"],
        "exclusive-increment",
        NoAdditionalScratch,
        super::super::numeric::bind_range_increment_exclusive,
        NativeCollectionPrimitive::RangeIncrementExclusive
    );
    factory!(
        RANGE_INCLUSIVE_INCREMENT,
        &["range"],
        "inclusive-increment",
        NoAdditionalScratch,
        super::super::numeric::bind_range_increment_inclusive,
        NativeCollectionPrimitive::RangeIncrementInclusive
    );
    factory!(
        ACCESS_SCALAR,
        &["access"],
        "scalar",
        CanonicalFinalize,
        super::super::numeric::bind_semantic_scalar_access,
        NativeCollectionPrimitive::StringScalarAccess
    );
    factory!(
        ACCESS_RANGE,
        &["access"],
        "range",
        ImplementationMemoryClass::PackedStringMatrixOrCanonicalFinalize,
        super::super::numeric::bind_semantic_range_access,
        NativeCollectionPrimitive::StringRangeAccess
    );
    factory!(
        ACCESS_COLUMN,
        &["access"],
        "column",
        CanonicalFinalize,
        super::super::numeric::bind_snapshot_access,
        NativeCollectionPrimitive::RecordFieldAccess
    );
    factory!(
        CORE_ASSIGN_INDEXED_AXIS,
        &["core", "assign"],
        "indexed-axis",
        ImplementationMemoryClass::PackedUnsignedMatrixUpdateOrCanonicalFinalize,
        super::super::numeric::bind_indexed_assign,
        NativeCollectionPrimitive::MatrixIndexedReplace
    );
    #[cfg(feature = "convert")]
    factory!(
        @features CONVERT_KIND, &["pure_text", "convert"],
        &["convert"],
        "kind",
        CanonicalFinalize,
        super::super::conversion::bind_kind_conversion,
        NativeCollectionPrimitive::MatrixConversion
    );
    #[cfg(feature = "convert")]
    factory!(
        @features CONVERT_SET, &["pure_text", "convert"],
        &["convert"],
        "set",
        ImplementationMemoryClass::CanonicalSortUnique,
        super::super::set_conversion::bind,
        NativeCollectionPrimitive::MatrixToSetConversion
    );
    #[cfg(feature = "convert")]
    factory!(
        @features CONVERT_MAP, &["pure_text", "convert"],
        &["convert"], "map", ImplementationMemoryClass::CanonicalSortUnique,
        super::super::set_conversion::bind_map, NativeCollectionPrimitive::MatrixToMapConversion
    );
    factory!(
        SET_DEFINE,
        &["set"],
        "define",
        ImplementationMemoryClass::CanonicalSortUnique,
        super::super::set::bind_set_define,
        NativeCollectionPrimitive::SetPack(0)
    );
    factory!(
        SET_UNION,
        &["set"],
        "union",
        ImplementationMemoryClass::CanonicalSortUnique,
        super::super::set::bind_union,
        NativeCollectionPrimitive::SetUnion
    );
    factory!(
        SET_DIFFERENCE,
        &["set"],
        "difference",
        ImplementationMemoryClass::CanonicalSortUnique,
        super::super::set::bind_difference,
        NativeCollectionPrimitive::SetDifference
    );
    factory!(
        SET_INTERSECTION,
        &["set"],
        "intersection",
        ImplementationMemoryClass::CanonicalSortUnique,
        super::super::set::bind_intersection,
        NativeCollectionPrimitive::SetIntersection
    );
    factory!(
        SET_SUBSET,
        &["set"],
        "subset",
        NoAdditionalScratch,
        super::super::set::bind_subset,
        NativeCollectionPrimitive::SetSubset
    );
    factory!(
        SET_SIZE,
        &["set"],
        "size",
        NoAdditionalScratch,
        super::super::set::bind_size,
        NativeCollectionPrimitive::SetSize
    );
    factory!(
        SET_ELEMENT_OF,
        &["set"],
        "element-of",
        NoAdditionalScratch,
        super::super::set::bind_element_of,
        NativeCollectionPrimitive::SetContains
    );
    factory!(
        SET_NOT_ELEMENT_OF,
        &["set"],
        "not-element-of",
        NoAdditionalScratch,
        super::super::set::bind_not_element_of,
        NativeCollectionPrimitive::SetNotContains
    );
    factory!(
        COMPARE_EQ,
        &["compare"],
        "eq",
        NoAdditionalScratch,
        super::super::numeric::bind_semantic_equal,
        NativeCollectionPrimitive::StringEqual
    );
    factory!(
        COMPARE_NEQ,
        &["compare"],
        "neq",
        NoAdditionalScratch,
        super::super::numeric::bind_semantic_not_equal,
        NativeCollectionPrimitive::StringNotEqual
    );
    factory!(
        STRING_CONCAT,
        &["string"],
        "concat",
        NoAdditionalScratch,
        super::super::text::bind_concat,
        NativeCollectionPrimitive::StringConcat
    );
    factory!(
        STATS_SUM,
        &["stats"],
        "sum",
        NoAdditionalScratch,
        super::super::numeric::scalar_sum::bind,
        NativeCollectionPrimitive::Sum
    );
    factory!(
        STATS_SUM_COLUMN,
        &["stats", "sum"],
        "column",
        NoAdditionalScratch,
        super::super::numeric::bind_sum_columns,
        NativeCollectionPrimitive::SumColumns
    );
    factory!(
        STATS_SUM_ROW,
        &["stats", "sum"],
        "row",
        NoAdditionalScratch,
        super::super::numeric::bind_sum_rows,
        NativeCollectionPrimitive::SumRows
    );
    #[cfg(feature = "sequence_sort")]
    factory!(
        @features SEQUENCE_SORT_INDICES, &["pure_text", "sequence_sort"],
        &["sequence"],
        "sort-indices",
        CanonicalFinalize,
        super::super::sequence_sort::bind,
        NativeCollectionPrimitive::SortIndices
    );
    #[cfg(feature = "sequence_sort")]
    factory!(
        @features TABLE_SORT_INDICES, &["pure_text", "sequence_sort"],
        &["table"], "sort-indices", CanonicalFinalize,
        super::super::sequence_sort::bind_table, NativeCollectionPrimitive::TableSortIndices
    );
    #[cfg(feature = "pure_text")]
    factory!(
        TEXT_LINES,
        &["text"],
        "lines",
        NoAdditionalScratch,
        super::super::text_ops::bind_lines,
        NativeCollectionPrimitive::TextLines
    );
    #[cfg(feature = "pure_text")]
    factory!(
        TEXT_SPLIT, &["text"], "split", NoAdditionalScratch,
        super::super::text_ops::bind_split, NativeCollectionPrimitive::TextSplit
    );
    #[cfg(feature = "pure_text")]
    factory!(
        TEXT_SPLIT_ONCE, &["text"], "split-once", CanonicalFinalize,
        super::super::text_ops::bind_split_once, NativeCollectionPrimitive::TextSplitOnce
    );
    #[cfg(feature = "pure_text")]
    factory!(
        TEXT_REPLACE, &["text"], "replace", CanonicalFinalize,
        super::super::text_ops::bind_replace, NativeCollectionPrimitive::TextReplace
    );
    #[cfg(feature = "pure_text")]
    factory!(
        NUMBER_FORMAT_RADIX, &["number"], "format-radix", CanonicalFinalize,
        super::super::text_ops::bind_format_radix, NativeCollectionPrimitive::NumberFormatRadix
    );
    #[cfg(feature = "pure_text")]
    factory!(
        TEXT_JOIN,
        &["text"],
        "join",
        CanonicalFinalize,
        super::super::text_ops::bind_join,
        NativeCollectionPrimitive::TextJoin
    );
    #[cfg(feature = "pure_text")]
    factory!(
        JOINED_LENGTH,
        &["text"],
        "joined-length",
        CanonicalFinalize,
        super::super::pure_text::bind_joined_length,
        NativeCollectionPrimitive::JoinedLength
    );
    #[cfg(feature = "pure_text")]
    factory!(
        JOINED_FIRST_POSITION,
        &["text"],
        "joined-first-position",
        CanonicalFinalize,
        super::super::pure_text::bind_joined_first_position,
        NativeCollectionPrimitive::JoinedFirstPosition
    );
    #[cfg(all(feature = "convert", feature = "pure_text"))]
    factory!(
        @features JOINED_GRAPHEME_SET, &["pure_text", "convert"],
        &["convert"],
        "joined-graphemes",
        ImplementationMemoryClass::CanonicalSortUnique,
        super::super::set_conversion::bind_joined_graphemes,
        NativeCollectionPrimitive::JoinedGraphemeSetConversion
    );
    #[cfg(feature = "pure_text")]
    factory!(
        NUMBER_PARSE_U64,
        &["number"],
        "parse-u64",
        CanonicalFinalize,
        super::super::pure_text::bind_parse_u64,
        NativeCollectionPrimitive::NumberParseU64
    );
    #[cfg(feature = "pure_text")]
    factory!(
        NUMBER_FORMAT,
        &["number"],
        "format",
        CanonicalFinalize,
        super::super::pure_text::bind_format,
        NativeCollectionPrimitive::NumberFormat
    );
    #[cfg(feature = "pure_text")]
    factory!(
        SEQUENCE_LENGTH,
        &["sequence"],
        "length",
        CanonicalFinalize,
        super::super::pure_text::bind_length,
        NativeCollectionPrimitive::SequenceLength
    );
    #[cfg(feature = "pure_text")]
    factory!(
        TEXT_BYTE_LENGTH,
        &["text"],
        "byte-length",
        CanonicalFinalize,
        super::super::pure_text::bind_byte_length,
        NativeCollectionPrimitive::TextByteLength
    );
    #[cfg(feature = "sequence_buffers")]
    factory!(@features SEQUENCE_WITH_CAPACITY, &["sequence_buffers"], &["sequence"], "with-capacity", CanonicalFinalize,
        super::super::sequence_buffers::bind_with_capacity, NativeCollectionPrimitive::SequenceWithCapacity);
    #[cfg(feature = "sequence_buffers")]
    factory!(@features SEQUENCE_RESERVE, &["sequence_buffers"], &["sequence"], "reserve", CanonicalFinalize,
        super::super::sequence_buffers::bind_reserve, NativeCollectionPrimitive::SequenceReserve);
    #[cfg(feature = "sequence_buffers")]
    factory!(@features SEQUENCE_APPEND, &["sequence_buffers"], &["sequence"], "append", CanonicalFinalize,
        super::super::sequence_buffers::bind_append, NativeCollectionPrimitive::SequenceAppend);
    #[cfg(feature = "sequence_buffers")]
    factory!(@features SEQUENCE_APPEND_LE_BYTES, &["sequence_buffers"], &["sequence"], "append-le-bytes", CanonicalFinalize,
        super::super::sequence_buffers::bind_append_le_bytes, NativeCollectionPrimitive::SequenceAppendLeBytes);
    #[cfg(feature = "sequence_buffers")]
    factory!(@features SEQUENCE_APPEND_SUBLIST, &["sequence_buffers"], &["sequence"], "append-sublist", CanonicalFinalize,
        super::super::sequence_buffers::bind_append_sublist, NativeCollectionPrimitive::SequenceAppendSublist);
    #[cfg(feature = "sequence_buffers")]
    factory!(@features SEQUENCE_CLEAR, &["sequence_buffers"], &["sequence"], "clear", CanonicalFinalize,
        super::super::sequence_buffers::bind_clear, NativeCollectionPrimitive::SequenceClear);
    #[cfg(feature = "map_ops")]
    factory!(
        @features MAP_NEW, &["map_ops"], &["map"], "new", CanonicalFinalize,
        super::super::composite::bind_composite_pack,
        NativeCollectionPrimitive::MapNew
    );
    #[cfg(feature = "map_ops")]
    factory!(
        @features MAP_INSERT, &["map_ops"], &["map"], "insert", CanonicalFinalize,
        super::super::numeric::bind_map_insert, NativeCollectionPrimitive::MapInsert
    );
    #[cfg(feature = "map_ops")]
    factory!(
        @features MAP_CONTAINS_KEY, &["map_ops"], &["map"], "contains-key", NoAdditionalScratch,
        super::super::numeric::bind_map_contains_key, NativeCollectionPrimitive::MapContainsKey
    );
    #[cfg(feature = "map_ops")]
    factory!(
        @features MAP_HISTOGRAM, &["map_ops"],
        &["map"],
        "histogram",
        crate::intrinsics::map_ops::Operation::Histogram.memory(),
        super::bind_histogram,
        NativeCollectionPrimitive::StringHistogram
    );
    #[cfg(feature = "map_ops")]
    factory!(
        @features MAP_KEYS, &["map_ops"],
        &["map"],
        "keys",
        crate::intrinsics::map_ops::Operation::Keys.memory(),
        super::bind_keys,
        NativeCollectionPrimitive::StringMapKeys
    );
    #[cfg(feature = "map_ops")]
    factory!(
        @features MAP_VALUES, &["map_ops"],
        &["map"],
        "values",
        crate::intrinsics::map_ops::Operation::Values.memory(),
        super::bind_values,
        NativeCollectionPrimitive::StringMapValues
    );
}

use linkage_factories::*;

pub(super) fn register_composite_pack(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    CORE_COMPOSITE_PACK.install(builder)
}

pub(super) fn register_enum_pack(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    CORE_ENUM_PACK.install(builder)
}

pub(super) fn register_ranges(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    for factory in [
        &RANGE_EXCLUSIVE,
        &RANGE_INCLUSIVE,
        &RANGE_EXCLUSIVE_INCREMENT,
        &RANGE_INCLUSIVE_INCREMENT,
    ] {
        factory.install(builder)?;
    }
    Ok(())
}

pub(super) fn register_access(builder: &mut FunctionCatalogBuilder, scalar: bool) -> MResult<()> {
    if scalar {
        ACCESS_SCALAR.install(builder)
    } else {
        ACCESS_RANGE.install(builder)
    }
}

pub(super) fn register_column_access(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    ACCESS_COLUMN.install(builder)
}

pub(super) fn register_indexed_assignment(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    CORE_ASSIGN_INDEXED_AXIS.install(builder)
}

#[cfg(feature = "convert")]
pub(super) fn register_conversion(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    CONVERT_KIND.install(builder)
}

#[cfg(feature = "convert")]
pub(super) fn register_set_conversion(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    CONVERT_SET.install(builder)?;
    CONVERT_MAP.install(builder)?;
    #[cfg(feature = "pure_text")]
    JOINED_GRAPHEME_SET.install(builder)?;
    Ok(())
}

pub(super) fn register_set_operations(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    SET_DEFINE.install(builder)?;
    SET_UNION.install(builder)?;
    SET_DIFFERENCE.install(builder)?;
    SET_INTERSECTION.install(builder)?;
    SET_SUBSET.install(builder)?;
    SET_SIZE.install(builder)?;
    SET_ELEMENT_OF.install(builder)?;
    SET_NOT_ELEMENT_OF.install(builder)
}

pub(super) fn register_string_comparisons(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    COMPARE_EQ.install(builder)?;
    COMPARE_NEQ.install(builder)
}

pub(super) fn register_string_concat(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    STRING_CONCAT.install(builder)
}

pub(super) fn register_sums(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    STATS_SUM.install(builder)?;
    STATS_SUM_COLUMN.install(builder)?;    STATS_SUM_ROW.install(builder)
}

#[cfg(feature = "sequence_sort")]
pub(super) fn register_sort(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    SEQUENCE_SORT_INDICES.install(builder)?;
    TABLE_SORT_INDICES.install(builder)
}

#[cfg(any(feature = "native-artifact", feature = "pure_text"))]
struct FactoryWitness {
    primitive: NativeCollectionPrimitive,
    #[cfg(feature = "native-artifact")]
    linkage: &'static super::native_factory_linkage::NativeLinkedFactory,
}

pub(in crate::resident) fn make_entry(
    module: &[&str],
    name: &str,
    memory: ImplementationMemoryClass,
    factory: ResidentKernelFactory,
    primitive: NativeCollectionPrimitive,
    linkage: &'static super::native_factory_linkage::NativeLinkedFactory,
) -> ResidentKernelFactoryEntry {
    let key = ResidentOperationKey::new(
        module.iter().map(|part| (*part).into()).collect(),
        name.into(),
    )
    .expect("maintained collection registration has a valid key");
    let entry = ResidentKernelFactoryEntry::new(key, memory, factory);
    // Retain the owner's ONE private certificate, including its original
    // lowering evidence. Public semantic/cost replacements invalidate both.
    #[cfg(not(feature = "native-artifact"))]
    let _ = (primitive, linkage);
    #[cfg(all(feature = "pure_text", not(feature = "native-artifact")))]
    let text_set = {
        #[cfg(feature = "convert")]
        {
            matches!(primitive, NativeCollectionPrimitive::MatrixToSetConversion
                | NativeCollectionPrimitive::MatrixToMapConversion
                | NativeCollectionPrimitive::JoinedGraphemeSetConversion)
        }
        #[cfg(not(feature = "convert"))]
        { false }
    };
    #[cfg(all(feature = "pure_text", not(feature = "native-artifact")))]
    let entry = if text_set || matches!(
        primitive,
        NativeCollectionPrimitive::StringEqual
            | NativeCollectionPrimitive::StringNotEqual
            | NativeCollectionPrimitive::RangeInclusive
            | NativeCollectionPrimitive::StringScalarAccess
            | NativeCollectionPrimitive::SetContains
            | NativeCollectionPrimitive::SequenceLength
            | NativeCollectionPrimitive::JoinedLength
            | NativeCollectionPrimitive::JoinedFirstPosition
            | NativeCollectionPrimitive::TextLines
            | NativeCollectionPrimitive::TextJoin
            | NativeCollectionPrimitive::MatrixSubtract
    ) {
        entry.with_lowering_witness(Arc::new(FactoryWitness { primitive }))
    } else {
        entry
    };
    #[cfg(feature = "native-artifact")]
    let entry = entry.with_lowering_witness(Arc::new(FactoryWitness { primitive, linkage }));
    entry
}

#[cfg(feature = "pure_text")]
pub(super) fn register_text(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    // The compact lines constructor has no generic repacking workspace; its
    // leaf still admits the complete real container, payload and shape scratch.
    TEXT_LINES.install(builder)?;
    TEXT_SPLIT.install(builder)?;
    TEXT_SPLIT_ONCE.install(builder)?;
    TEXT_REPLACE.install(builder)?;
    NUMBER_FORMAT_RADIX.install(builder)?;
    TEXT_JOIN.install(builder)?;
    JOINED_LENGTH.install(builder)?;
    JOINED_FIRST_POSITION.install(builder)
}

#[cfg(feature = "pure_text")]
pub(crate) fn register_pure_text(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    NUMBER_PARSE_U64.install(builder)?;
    NUMBER_FORMAT.install(builder)?;
    SEQUENCE_LENGTH.install(builder)?;
    TEXT_BYTE_LENGTH.install(builder)
}

#[cfg(feature = "sequence_buffers")]
pub(crate) fn register_sequence_buffers(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    SEQUENCE_WITH_CAPACITY.install(builder)?;
    SEQUENCE_RESERVE.install(builder)?;
    SEQUENCE_APPEND.install(builder)?;
    SEQUENCE_APPEND_LE_BYTES.install(builder)?;
    SEQUENCE_APPEND_SUBLIST.install(builder)?;
    SEQUENCE_CLEAR.install(builder)
}

#[cfg(feature = "map_ops")]
fn bind_histogram(
    request: &mech_core::ResidentKernelBindRequest<'_>,
) -> Result<mech_core::BoundResidentKernel, mech_core::ResidentKernelBindError> {
    super::map_ops::bind(request, crate::intrinsics::map_ops::Operation::Histogram)
}

#[cfg(feature = "map_ops")]
fn bind_keys(
    request: &mech_core::ResidentKernelBindRequest<'_>,
) -> Result<mech_core::BoundResidentKernel, mech_core::ResidentKernelBindError> {
    super::map_ops::bind(request, crate::intrinsics::map_ops::Operation::Keys)
}

#[cfg(feature = "map_ops")]
fn bind_values(
    request: &mech_core::ResidentKernelBindRequest<'_>,
) -> Result<mech_core::BoundResidentKernel, mech_core::ResidentKernelBindError> {
    super::map_ops::bind(request, crate::intrinsics::map_ops::Operation::Values)
}

#[cfg(feature = "map_ops")]
pub(super) fn register_maps(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    MAP_NEW.install(builder)?;
    MAP_INSERT.install(builder)?;
    MAP_CONTAINS_KEY.install(builder)?;
    MAP_HISTOGRAM.install(builder)?;
    MAP_KEYS.install(builder)?;
    MAP_VALUES.install(builder)
}

#[cfg(any(feature = "native-artifact", feature = "pure_text"))]
pub(crate) fn primitive(entry: &ResidentKernelFactoryEntry) -> Option<NativeCollectionPrimitive> {
    entry
        .lowering_witness::<FactoryWitness>()
        .map(|witness| witness.primitive)
}

#[cfg(feature = "native-artifact")]
pub(super) fn linkage(
    entry: &ResidentKernelFactoryEntry,
) -> Option<&'static super::native_factory_linkage::NativeLinkedFactory> {
    entry
        .lowering_witness::<FactoryWitness>()
        .map(|witness| witness.linkage)
}
