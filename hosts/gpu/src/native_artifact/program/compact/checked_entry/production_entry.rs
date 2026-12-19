//! Typed premises for production checked admission. Source row facts describe
//! logical values, while selected code must establish physical backing.

use super::{admission, invalid};
use crate::native_artifact::program::compact::recipes::Recipe;
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op, WorkDag};
use crate::native_artifact::{CompactPort, CompactPortKind as Kind, NativeCompileError};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Value, NativeProgramFacts as Facts,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct RowVersion {
    pub value: Value,
    pub at: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct RowExtent {
    pub exact: Option<Expr>,
    pub minimum: u64,
    pub upper: Expr,
    pub reservation: Option<Expr>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct RowFact {
    pub row: RowVersion,
    #[serde(serialize_with = "serialize_kind")]
    pub kind: Kind,
    pub extent: RowExtent,
}

pub(super) fn serialize_kind<S: serde::Serializer>(kind: &Kind, out: S) -> Result<S::Ok, S::Error> {
    out.serialize_u64(*kind as u64)
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct Loan {
    pub port: usize,
    pub fact: RowFact,
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct Join {
    pub left: Loan,
    pub right: Loan,
    pub result: RowFact,
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct Publication {
    pub returned: RowVersion,
    pub acquired_at: u32,
}

#[derive(Clone)]
pub(in crate::native_artifact::program::compact) struct ProductionEntry {
    pub dag: WorkDag,
    pub(super) source: Source,
}

#[derive(Clone)]
pub(super) enum Source {
    Join(Join, Publication),
    Scan(std::sync::Arc<super::production_scan::ScanCertificate>),
    Writer(std::sync::Arc<super::nested_table::ReducedWriter>),
}

pub(super) fn verify_buffer_recipe(
    actions: &[Recipe],
    site: u32,
    source: Option<RowVersion>,
    payload: Option<RowVersion>,
    result: RowVersion,
) -> Result<(), NativeCompileError> {
    let Some(Recipe::Buffer { operands, output, .. }) = actions.get(site as usize) else {
        return Err(invalid("prepared production entry lost a certified buffer action"));
    };
    if *output != result.value
        || source.is_some_and(|row| operands.first() != Some(&row.value))
        || payload.is_some_and(|row| operands.get(1) != Some(&row.value))
    {
        return Err(invalid("prepared production entry changed a certified current row binding"));
    }
    Ok(())
}

impl ProductionEntry {
    /// Certify a complete acyclic concatenation of borrowed rows. This starts
    /// with the public port lengths and follows every reachable definition to
    /// the public return. Other control/effect classes need their own premises.
    pub fn acyclic_join(
        facts: &Facts<'_>,
        inputs: &[CompactPort],
    ) -> Result<Option<Self>, NativeCompileError> {
        let plan = facts.plan();
        if !plan.iterations().is_empty()
            || !plan.collections().is_empty()
            || inputs.len() != 2
            || !inputs.iter().all(|port| port.admits_byte_row())
        {
            return Ok(None);
        }
        let mut dag = WorkDag::default();
        let mut rows = BTreeMap::new();
        for (port, input) in plan.inputs().iter().enumerate() {
            let value = input.value();
            let length = dag.row_length(port, Kind::U8).unwrap();
            rows.insert(
                value.get(),
                Loan {
                    port,
                    fact: RowFact {
                        row: RowVersion {
                            value,
                            at: plan.entry(),
                        },
                        kind: Kind::U8,
                        extent: RowExtent {
                            exact: Some(length),
                            minimum: 0,
                            upper: length,
                            reservation: None,
                        },
                    },
                },
            );
        }
        let mut site = plan.entry();
        let mut join: Option<Join> = None;
        let mut result = None;
        for _ in 0..plan.blocks().len() {
            let block = &plan.blocks()[site as usize];
            match block.action() {
                Action::Scalar(Scalar::None) => (),
                Action::Scalar(Scalar::Copy { source, output }) => {
                    if Some(*source) == result {
                        result = Some(*output);
                    } else if let Some(mut loan) = rows.get(&source.get()).copied() {
                        loan.fact.row = RowVersion {
                            value: *output,
                            at: site,
                        };
                        rows.insert(output.get(), loan);
                    } else {
                        return Ok(None);
                    }
                }
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } if template.primitive() == Primitive::MatrixHorizontal(2) && join.is_none() => {
                    let [left, right] = operands.as_ref() else {
                        return Ok(None);
                    };
                    let (Some(&left), Some(&right)) =
                        (rows.get(&left.get()), rows.get(&right.get()))
                    else {
                        return Ok(None);
                    };
                    if !admission::bytes(plan.values()[output.get() as usize].definition().body()) {
                        return Ok(None);
                    }
                    let upper = dag
                        .binary(Op::Add, left.fact.extent.upper, right.fact.extent.upper)
                        .ok_or_else(|| {
                            invalid("production row length exceeds arithmetic bounds")
                        })?;
                    join = Some(Join {
                        left,
                        right,
                        result: RowFact {
                            row: RowVersion {
                                value: *output,
                                at: site,
                            },
                            kind: Kind::U8,
                            extent: RowExtent {
                                exact: Some(upper),
                                minimum: 0,
                                upper,
                                reservation: Some(upper),
                            },
                        },
                    });
                    result = Some(*output);
                }
                _ => return Ok(None),
            }
            match block.terminator() {
                Term::Scalar(Branch::Jump(next)) => site = next,
                Term::Scalar(Branch::Complete) => {
                    let (Some(join), Some(value)) = (join, result) else {
                        return Ok(None);
                    };
                    if plan.outputs()[0].value() != value {
                        return Ok(None);
                    }
                    let publication = Publication {
                        returned: RowVersion { value, at: site },
                        acquired_at: join.result.row.at,
                    };
                    return Ok(Some(Self {
                        dag,
                        source: Source::Join(join, publication),
                    }));
                }
                _ => return Ok(None),
            }
        }
        Ok(None)
    }

    pub fn owns_backing(&self) -> bool {
        match &self.source {
            Source::Join(join, _) => join.result.extent.reservation.is_some(),
            Source::Scan(scan) => scan.owns_backing(),
            Source::Writer(writer) => writer.owns_backing(),
        }
    }

    pub(super) fn striped_index(&self) -> Option<super::nested_table::StripedIndexProof> {
        let Source::Writer(writer) = &self.source else { return None };
        writer.striped_index()
    }

    pub(super) fn prepared_scan(&self) -> Option<&super::nested_table::PreparedScan> {
        let Source::Writer(writer) = &self.source else { return None };
        writer.prepared_scan()
    }

    pub(super) fn history_packets(&self) -> std::collections::BTreeMap<u32, (usize, crate::native_artifact::compact_runtime::HistoryLayout)> {
        match &self.source {
            Source::Writer(writer) => writer.history_packets(),
            _ => Default::default(),
        }
    }

    pub(super) fn publication(&self) -> Option<RowVersion> {
        match &self.source {
            Source::Join(_, publication) => Some(publication.returned),
            Source::Scan(scan) => scan.publication(),
            Source::Writer(writer) => Some(writer.publication()),
        }
    }

    pub(super) fn scope_at(&self, header: u32) -> Option<u32> {
        match &self.source {
            Source::Scan(scan) => scan.scope_at(header),
            Source::Writer(writer) => writer.scope_at(header),
            Source::Join(..) => None,
        }
    }

    pub(super) fn spans(&self) -> Vec<super::production_spans::SourceSpan> {
        match &self.source {
            Source::Scan(scan) => scan.spans().collect(),
            Source::Writer(writer) => writer.spans().collect(),
            Source::Join(..) => Vec::new(),
        }
    }

    pub fn output(&self) -> CompactPort {
        CompactPort {
            kind: Kind::U8,
            // A successful concatenation of two checked row loans has one row.
            // Its dependent column count is expressed by the certificate DAG.
            shape: Some(crate::native_artifact::CompactShape {
                row_min: 1,
                row_max: 1,
                column_min: 0,
                column_max: u64::MAX,
                equal_extents: false,
            }),
            word_offset: 0,
        }
    }

    pub fn report(&self) -> serde_json::Value {
        match &self.source {
            Source::Join(join, publication) => serde_json::json!({
                "whole_entry": {"source_certificate": "row_concatenation", "selected_code": "pending"},
                "row_join": join,
                "publication": publication,
                "expressions": self.dag.records(),
            }),
            Source::Scan(scan) => scan.report(),
            Source::Writer(writer) => writer.report(),
        }
    }
}
