//! Elide a private line matrix, then push compatible consumers of an
//! empty-separator line join onto its source.
//! The rewritten operations have the same output schemas and charge only
//! their own traversal and temporary storage.
use super::*;
use crate::resident::native_collection_semantics::{NativeCollectionPrimitive as P, primitive};
use mech_core::FunctionCatalog;

#[cfg(all(feature = "convert", feature = "native-artifact"))]
#[path = "joined_first_position.rs"]
mod joined_first_position;

struct JoinedTextRewrite {
    source: PendingValue,
    consumers: Vec<(usize, OperationReference)>,
}

impl SemanticBuilder {
    fn pending_node_reads(&self) -> Vec<u32> {
        let mut reads = vec![0u32; self.nodes.len()];
        for value in self
            .nodes
            .iter()
            .flat_map(|node| node.inputs.iter().copied())
            .chain(self.outputs.iter().map(|output| output.source))
            .chain(self.constraints.iter().map(|constraint| constraint.value))
        {
            if let PendingValue::Node(index) = value {
                reads[index as usize] = reads[index as usize].saturating_add(1);
            }
        }
        reads
    }

    // Both calls have passed ordinary overload and shape checking. Keep
    // the join at its original site and let its maintained binder consume
    // the String directly. No other reader may need the matrix, and no
    // fallible work may intervene between the two original calls.
    fn fuse_private_line_joins(&mut self, catalog: &FunctionCatalog) {
        use crate::resident::collection_reductions::{CountKeyKind, unrestricted_row};
        let mut rewrites = BTreeMap::new();
        for (index, pair) in self.nodes.windows(2).enumerate() {
            let [lines, join] = pair else { unreachable!() };
            let [source] = lines.inputs.as_slice() else {
                continue;
            };
            let [PendingValue::Node(row), separator] = join.inputs.as_slice() else {
                continue;
            };
            if *row as usize != index
                || join.schema.body != SchemaBody::String
                || catalog_primitive(catalog, lines) != Some(P::TextLines)
                || catalog_primitive(catalog, join) != Some(P::TextJoin)
                || !lines.schema.finalize_ref().is_ok_and(|schema| {
                    unrestricted_row(&schema, CountKeyKind::String)
                        && schema.dimension_parameters()[0].lifetime()
                            == mech_core::DimensionLifetime::Turn
                })
                || ![*source, *separator].into_iter().all(|value| {
                    self.schema_draft(value)
                        .is_ok_and(|schema| schema.body == SchemaBody::String)
                })
            {
                continue;
            }
            rewrites.insert(*row, *source);
        }
        if rewrites.is_empty() {
            return;
        }
        let reads = self.pending_node_reads();
        rewrites.retain(|&index, _| reads[index as usize] == 1);
        for (row, source) in &rewrites {
            self.nodes[*row as usize + 1].inputs[0] = *source;
        }
        if !rewrites.is_empty() {
            self.replace_pending_nodes(rewrites.into_keys().map(|index| (index, None)).collect());
        }
    }

    pub(super) fn fuse_joined_text_consumers(&mut self) {
        if !self.states.is_empty()
            || self
                .nodes
                .iter()
                .any(|node| matches!(node.body, PendingNodeBody::Fsm(_)))
        {
            return;
        }
        let Some(catalog) = self.function_catalog.clone() else {
            return;
        };
        let catalog = catalog.as_ref();
        self.fuse_private_line_joins(catalog);
        let mut candidates = BTreeMap::new();
        for (index, node) in self.nodes.iter().enumerate() {
            let [source, PendingValue::Constant(separator)] = node.inputs.as_slice() else {
                continue;
            };
            if catalog_primitive(catalog, node) != Some(P::TextJoin)
                || node.schema.body != SchemaBody::String
                || !matches!(self.constants.get(*separator).map(|c| &c.data),
                    Some(ValueDataDraft::String(text)) if text.is_empty())
                || self
                    .schema_draft(*source)
                    .ok()
                    .is_none_or(|s| s.body != SchemaBody::String)
            {
                continue;
            }
            candidates.insert(
                index as u32,
                JoinedTextRewrite {
                    source: *source,
                    consumers: Vec::new(),
                },
            );
        }
        if candidates.is_empty() {
            return;
        }
        for value in self
            .outputs
            .iter()
            .map(|output| output.source)
            .chain(self.constraints.iter().map(|constraint| constraint.value))
        {
            if let PendingValue::Node(index) = value {
                candidates.remove(&index);
            }
        }
        for (index, node) in self.nodes.iter().enumerate() {
            for input in &node.inputs {
                let PendingValue::Node(producer) = input else {
                    continue;
                };
                if !candidates.contains_key(producer) {
                    continue;
                }
                if let Some(replacement) = replacement(catalog, node) {
                    candidates
                        .get_mut(producer)
                        .unwrap()
                        .consumers
                        .push((index, replacement));
                } else {
                    candidates.remove(producer);
                }
            }
        }
        candidates.retain(|_, rewrite| !rewrite.consumers.is_empty());
        if candidates.is_empty() {
            return;
        }

        #[cfg(all(feature = "convert", feature = "native-artifact"))]
        let has_joined_set = candidates.values().any(|rewrite| {
            rewrite
                .consumers
                .iter()
                .any(|(_, operation)| operation.operation_name == "joined-graphemes")
        });
        for rewrite in candidates.values() {
            for (index, operation) in &rewrite.consumers {
                let node = &mut self.nodes[*index];
                let PendingNodeBody::Operation {
                    operation: selected,
                    ..
                } = &mut node.body
                else {
                    unreachable!("proved consumer operation");
                };
                *selected = operation.clone();
                node.inputs[0] = rewrite.source;
            }
        }
        self.replace_pending_nodes(candidates.into_keys().map(|index| (index, None)).collect());
        #[cfg(all(feature = "convert", feature = "native-artifact"))]
        if has_joined_set {
            if !cfg!(feature = "thin-general") {
                self.fuse_joined_first_positions();
            }
        }
    }
}

fn maintained_contract_matches(
    operation: &OperationReference,
    inputs: usize,
    output: &SchemaBody,
    contract: &OperationContractDeclaration,
) -> bool {
    mech_core::maintained_operation_contract(
        &operation.canonical_name(),
        inputs,
        matches!(output, SchemaBody::Matrix { .. }),
    )
    .as_ref()
        == Some(contract)
}

fn catalog_primitive(catalog: &FunctionCatalog, node: &PendingNode) -> Option<P> {
    let PendingNodeBody::Operation {
        operation,
        contract: Some(contract),
        requirement: None,
        ..
    } = &node.body
    else {
        return None;
    };
    if node.state.is_some()
        || contract.interaction != mech_core::ExternalInteraction::Pure
        || !maintained_contract_matches(operation, node.inputs.len(), &node.schema.body, contract)
    {
        return None;
    }
    primitive(catalog.resident_factory(&operation.module_path, &operation.operation_name)?)
}

fn replacement(catalog: &FunctionCatalog, node: &PendingNode) -> Option<OperationReference> {
    if node.inputs.len() != 1 {
        return None;
    }
    let (module, name, expected) = match catalog_primitive(catalog, node)? {
        P::SequenceLength if node.schema.body == SchemaBody::UnsignedInteger(IntegerWidth::W64) => {
            ("text", "joined-length", P::JoinedLength)
        }
        #[cfg(feature = "convert")]
        P::MatrixToSetConversion
            if crate::resident::set_conversion::supports_grapheme_set_target(
                &node.schema.finalize_ref().ok()?,
            ) =>
        {
            (
                "convert",
                "joined-graphemes",
                P::JoinedGraphemeSetConversion,
            )
        }
        _ => return None,
    };
    let operation = OperationReference {
        module_path: Box::new([module.into()]),
        operation_name: name.into(),
    };
    (primitive(catalog.resident_factory(&operation.module_path, name)?) == Some(expected))
        .then_some(operation)
}
