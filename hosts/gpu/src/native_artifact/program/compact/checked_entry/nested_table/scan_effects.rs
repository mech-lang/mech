//! Bounds for the source effects of a scan. Reports are only a rendering of
//! the admitted row, selector, cursor, and work facts.

use super::{
    CompactPortKind, Expr, IndexedEffect, RowFact, RowVersion, Site, scan_frame_owners, scan_output,
    scan_rows,
};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Clone, Copy, Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Span {
    pub row: RowVersion,
    pub start: RowVersion,
    pub length: RowVersion,
    pub maximum_bytes: Expr,
    pub total_bytes: Expr,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact::checked_entry) enum Change {
    Reserve {
        amount: RowVersion,
    },
    Capacity {
        amount: RowVersion,
    },
    Append {
        elements: u64,
        total: Option<Expr>,
        returned: Option<RowVersion>,
    },
    Span(Span),
    Clear,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact::checked_entry) struct BufferChange {
    pub before: Option<RowFact>,
    pub after: RowFact,
    pub copied: Expr,
    pub change: Change,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum IndexWitness {
    LatestCache,
    RewindHeader,
    CarriedCache,
    ParserHeader,
    ParserRecord,
    ParserNodeWindow,
    PrecodeWidth,
    PrecodeItem,
    PrecodeCodeword,
    PrecodeExtra,
    PayloadInput,
    PayloadTable,
    ShortMatch,
    LongMatch,
    MatchTable,
    InitializedByteTable,
    HuffmanPhase,
    Tally,
}

pub(in crate::native_artifact::program::compact::checked_entry) struct KnownIndex {
    pub row: RowFact,
    pub selector: RowVersion,
    pub result: Option<RowFact>,
    pub returned: Option<RowVersion>,
    pub maximum_selector: Option<u64>,
    pub copied: Expr,
    pub witness: IndexWitness,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum Stage {
    Begin,
    Push,
    Finish,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum Collection {
    MatchTable,
    Cache,
    ZeroInitializer,
}

#[derive(Clone, Eq, PartialEq, Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct PhaseInitialization {
    pub scope: u32,
    pub elements: Vec<u64>,
}

pub(in crate::native_artifact::program::compact::checked_entry) struct Lifecycle {
    pub collection: u32,
    pub family: Collection,
    pub stage: Stage,
    pub row: RowFact,
    pub initialized_total: Expr,
    pub maximum_copy_bytes: Expr,
    pub phase: Option<PhaseInitialization>,
}

pub(in crate::native_artifact::program::compact::checked_entry) enum Effect {
    ScalarEnum {
        result: RowVersion,
        words: usize,
    },
    Indexed(IndexedEffect),
    KnownIndex(KnownIndex),
    GuardedRead {
        row: RowVersion,
        kind: CompactPortKind,
        selector: RowVersion,
        guard: Site,
        length: RowVersion,
        initialized_upper: Option<Expr>,
    },
    Length {
        row: RowFact,
        result: RowVersion,
        trace: Option<scan_rows::Proof>,
    },
    Projection {
        row: RowFact,
        field: usize,
        sources: Vec<RowVersion>,
        trace: Option<scan_rows::Proof>,
    },
    FrameProjection(scan_frame_owners::Projection),
    RowView { source: RowVersion, result: RowFact },
    Buffer(BufferChange),
    Collection(Lifecycle),
    CollectionRead {
        generator: u32,
        header: Site,
        latch: Site,
        input: RowFact,
        element: RowVersion,
    },
    Publication(scan_output::Proof),
}

impl Effect {
    pub fn extent_only(&self) -> bool {
        matches!(self, Self::KnownIndex(proof) if matches!(proof.witness, IndexWitness::MatchTable))
    }

    pub fn report(&self) -> Value {
        match self {
            Self::ScalarEnum { result, words } => json!({
                "access":"scalar-enum-pack", "result":result, "scalar_words":words,
            }),
            Self::Indexed(proof) => proof.report(),
            Self::KnownIndex(proof) => json!({
                "access": if proof.result.is_some() { "certified-replacement" } else { "certified-read" },
                "row": proof.row.row.value,
                "element_bytes": proof.row.kind.element_bytes(),
                "initialized_extent": proof.row.extent.upper,
                "maximum_copy_bytes": proof.copied,
                "selector_upper_bound": proof.maximum_selector,
                "source_fact": proof.row,
                "selector": proof.selector,
                "result_fact": proof.result,
                "returned_row": proof.returned,
                "witness": proof.witness,
            }),
            Self::GuardedRead {
                row,
                kind,
                selector,
                guard,
                length,
                initialized_upper,
            } => json!({
                "access":"guarded-row-read", "row":row.value, "guard":guard,
                "initialized_length_value":length.value, "initialized_extent":initialized_upper,
                "element_bytes":kind.element_bytes(), "copied_extent":0,
                "source_row":row, "selector":selector, "length":length,
            }),
            Self::Length { row, result, trace } => json!({
                "access":"row-metadata", "row":row.row.value, "initialized_extent":row.extent.upper,
                "element_bytes":row.kind.element_bytes(), "copied_extent":0,
                "source_fact":row, "result":result, "proof":trace,
            }),
            Self::Projection {
                row,
                field,
                sources,
                trace,
            } => json!({
                "access":"row-projection", "result":row.row.value, "projected_field":field,
                "source_rows":sources, "maximum_initialized_extent":row.extent.upper,
                "element_bytes":row.kind.element_bytes(), "copied_extent":0,
                "result_fact":row, "proof":trace,
            }),
            Self::FrameProjection(proof) => json!({
                "access":"frame-projection", "proof":proof, "copied_extent":0,
            }),
            Self::RowView { source, result } => json!({
                "access":"row-view", "source":source, "result_fact":result,
                "maximum_initialized_extent":result.extent.upper,
                "element_bytes":result.kind.element_bytes(), "copied_extent":0,
            }),
            Self::Buffer(bound) => bound.report(),
            Self::Collection(effect) => {
                let mut report = json!({
                    "access":"collection-lifecycle", "family":effect.family, "stage":effect.stage,
                    "collection":effect.collection, "row":effect.row.row.value, "result_fact":effect.row,
                    "element_bytes":effect.row.kind.element_bytes(), "total_initialized_extent":effect.initialized_total,
                    "maximum_copy_bytes":effect.maximum_copy_bytes,
                });
                if let Some(phase) = &effect.phase {
                    report["phase_initialization"] = json!(phase);
                }
                report
            }
            Self::CollectionRead {
                generator,
                header,
                latch,
                input,
                element,
            } => json!({
                "access":"collection-element-read", "iteration":generator, "header":header, "latch":latch,
                "source_fact":input, "element":element, "element_bytes":input.kind.element_bytes(),
                "initialized_extent":input.extent.upper, "copied_extent": 0,
            }),
            Self::Publication(proof) => json!({"access":"publication", "proof":proof}),
        }
    }
}

impl BufferChange {
    fn report(&self) -> Value {
        let mut report = json!({
            "row": self.before.map(|row| row.row.value).unwrap_or(self.after.row.value),
            "result":self.after.row.value, "element_bytes":self.after.kind.element_bytes(),
            "initialized_extent":self.before.map(|row| row.extent.upper),
            "result_extent":self.after.extent.upper, "maximum_copy_bytes":self.copied,
            "source_fact":self.before, "result_fact":self.after,
        });
        match &self.change {
            Change::Reserve { amount } => {
                report["access"] = "reserve".into();
                report["maximum_reserve_request"] = json!(self.after.extent.reservation);
                report["amount"] = json!(amount);
            }
            Change::Capacity { amount } => {
                report["access"] = "with-capacity".into();
                report["maximum_capacity_request"] = json!(self.after.extent.reservation);
                report["amount"] = json!(amount);
            }
            Change::Append {
                elements,
                total,
                returned,
            } => {
                report["access"] = "append".into();
                report["append_elements"] = (*elements).into();
                report["maximum_total_append_elements"] = json!(total);
                report["returned"] = json!(returned);
            }
            Change::Span(span) => {
                report["access"] = "append-span".into();
                report["maximum_span_bytes"] = json!(span.maximum_bytes);
                report["maximum_total_span_bytes"] = json!(span.total_bytes);
                report["span"] = json!(span);
            }
            Change::Clear => report["access"] = "clear".into(),
        }
        report
    }
}
