//! The reduced scan returns the selected current byte row through the same
//! public branch joins as its normal caller. The diagnostic outer loop and
//! stored writer supply separately proven initialized growth anchors.

use super::{
    Action, Bounds, CompactPortKind, Expr, Place, Primitive, RowExtent, RowFact, RowVersion, Shape,
    Site, SourceValue as Value, WorkOp, append_elements,
    scan_rows::{kind, merge},
    scan_values::{Transport, available},
};
use serde::Serialize;

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Proof {
    pub result: RowFact,
    pub alternatives: Vec<Route>,
    pub maximum_terminal_copy: Expr,
}

#[derive(Clone, Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Route {
    pub source: RowVersion,
    pub selected_field: Option<usize>,
    pub extent: RowExtent,
    pub anchor: Option<RowVersion>,
    pub appended: u64,
    // The final retained source value may be an alias of an earlier writer.
    // Record its actual producing operation without assuming physical consume.
    pub last_writer: Option<Site>,
}

pub(super) fn derive(bounds: &mut Bounds, shape: &Shape<'_, '_>, at: Site) -> Option<Proof> {
    let diagnostic = bounds.diagnostic_result?;
    let [output] = shape.plan().outputs() else {
        return None;
    };
    let returned = RowVersion {
        value: output.value(),
        at,
    };
    if kind(shape, returned.value)? != CompactPortKind::U8 {
        return None;
    }
    let values = Transport::new(shape);
    let alternatives = alternatives(bounds, &values, returned.value, at, 0)?;
    let mut extent = None;
    let mut unchanged = false;
    let mut flushed = false;
    let mut maximum_terminal_copy = bounds.graph.constant(0);
    for route in &alternatives {
        route.last_writer?;
        if route.anchor == Some(diagnostic) {
            match route.appended {
                0 => unchanged = true,
                1 => {
                    flushed = true;
                    let (_, before) = bounds.bounded_results[&diagnostic.value.get()];
                    maximum_terminal_copy =
                        bounds
                            .graph
                            .binary(WorkOp::Maximum, maximum_terminal_copy, before)?;
                }
                _ => return None,
            }
        }
        extent = Some(match extent {
            None => route.extent,
            Some(old) => merge(&mut bounds.graph, old, route.extent)?,
        });
    }
    if !unchanged || !flushed {
        return None;
    }
    Some(Proof {
        result: RowFact {
            row: returned,
            kind: CompactPortKind::U8,
            extent: extent?,
        },
        alternatives,
        maximum_terminal_copy,
    })
}

fn alternatives(
    bounds: &mut Bounds,
    values: &Transport<'_, '_>,
    value: Value,
    at: Site,
    depth: u8,
) -> Option<Vec<Route>> {
    if depth >= 16 {
        return None;
    }
    let shape = values.shape;
    let sources = values.sources_until(
        Place::value(value, at),
        |place| place.fields == [0] && bounds.bounded_results.contains_key(&place.value.get()),
        |_| Some(()),
    )?;
    let mut result = Vec::new();
    for source in sources {
        let current = RowVersion {
            value: source.value,
            at: source.at,
        };
        if let [0] = source.fields.as_slice() {
            let &(exit, upper) = bounds.bounded_results.get(&source.value.get())?;
            if !available(shape, exit, source.at) {
                return None;
            }
            let anchor = Some(RowVersion {
                value: source.value,
                at: exit,
            });
            result.push(Route {
                source: current,
                selected_field: Some(0),
                extent: RowExtent {
                    exact: None,
                    minimum: 0,
                    upper,
                    reservation: None,
                },
                anchor,
                appended: 0,
                last_writer: Some(exit),
            });
            continue;
        }
        if !source.fields.is_empty() || kind(shape, source.value)? != CompactPortKind::U8 {
            return None;
        }
        if let Some(port) = shape
            .plan()
            .inputs()
            .iter()
            .position(|port| port.value() == source.value)
        {
            let exact = bounds.graph.row_length(port, CompactPortKind::U8)?;
            result.push(Route {
                source: current,
                selected_field: None,
                extent: RowExtent {
                    exact: Some(exact),
                    minimum: 0,
                    upper: exact,
                    reservation: None,
                },
                anchor: None,
                appended: 0,
                last_writer: None,
            });
            continue;
        }

        let defined = shape.site(source.value)?;
        if !available(shape, defined, source.at) {
            return None;
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = shape.action(defined)
        else {
            return None;
        };
        let &row = operands.first()?;
        if *output != source.value || kind(shape, row)? != CompactPortKind::U8 {
            return None;
        }
        let mut routes = alternatives(bounds, values, row, defined, depth + 1)?;
        let operation = template.primitive();
        for route in &mut routes {
            route.source = current;
            route.selected_field = None;
            if operation == Primitive::SequenceReserve {
                // The old initialized extent survives even if reserve copies backing.
                continue;
            }
            let added = append_elements(shape, operation, operands, CompactPortKind::U8)?;
            let extent = &mut route.extent;
            let increment = bounds.graph.constant(added);
            extent.upper = bounds.graph.binary(WorkOp::Add, extent.upper, increment)?;
            extent.exact = match extent.exact {
                Some(exact) => Some(bounds.graph.binary(WorkOp::Add, exact, increment)?),
                None => None,
            };
            extent.minimum = extent.minimum.checked_add(added)?;
            extent.reservation = None;
            route.appended = route.appended.checked_add(added)?;
            route.last_writer = Some(defined);
        }
        result.extend(routes);
    }
    Some(result)
}
