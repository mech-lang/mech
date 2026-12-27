//! Push consumers of a private, empty-separator line join onto its source.
//! The rewritten operations have the same output schemas and charge only
//! their own traversal and temporary storage.
use super::*;
use mech_core::FunctionCatalog;
use crate::resident::native_collection_semantics::{NativeCollectionPrimitive as P, primitive};

#[cfg(all(feature = "convert", feature = "native-artifact"))]
#[path = "joined_first_position.rs"]
mod joined_first_position;

struct JoinedTextRewrite {
    source: PendingValue,
    consumers: Vec<(usize, OperationReference)>,
}

impl SemanticBuilder {
    pub(super) fn fuse_joined_text_consumers(&mut self) {
        if !self.states.is_empty()
            || self.nodes.iter().any(|node| matches!(node.body, PendingNodeBody::Fsm(_)))
        {
            return;
        }
        let Some(catalog) = self.function_catalog.as_ref() else {
            return;
        };
        let mut candidates = BTreeMap::new();
        for (index, node) in self.nodes.iter().enumerate() {
            let [source, PendingValue::Constant(separator)] = node.inputs.as_slice() else {
                continue;
            };
            if catalog_primitive(catalog, node) != Some(P::TextJoin)
                || node.schema.body != SchemaBody::String
                || !matches!(self.constants.get(*separator).map(|c| &c.data),
                    Some(ValueDataDraft::String(text)) if text.is_empty())
                || self.schema_draft(*source).ok().is_none_or(|s| s.body != SchemaBody::String)
            {
                continue;
            }
            candidates.insert(index as u32, JoinedTextRewrite { source: *source, consumers: Vec::new() });
        }
        if candidates.is_empty() {
            return;
        }
        for value in self.outputs.iter().map(|output| output.source)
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
                    candidates.get_mut(producer).unwrap().consumers.push((index, replacement));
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
            rewrite.consumers.iter().any(|(_, operation)| operation.operation_name == "joined-graphemes")
        });
        for rewrite in candidates.values() {
            for (index, operation) in &rewrite.consumers {
                let node = &mut self.nodes[*index];
                let PendingNodeBody::Operation { operation: selected, .. } = &mut node.body else {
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

    fn replace_pending_nodes(&mut self, replacements: BTreeMap<u32, Option<PendingValue>>) {
        let mut next = 0;
        let remap = (0..self.nodes.len() as u32)
            .map(|index| {
                if let Some(replacement) = replacements.get(&index) {
                    *replacement
                } else {
                    let retained = PendingValue::Node(next);
                    next += 1;
                    Some(retained)
                }
            })
            .collect::<Vec<_>>();
        let remapped = |value: PendingValue| match value {
            PendingValue::Node(index) => remap[index as usize],
            value => Some(value),
        };
        let mut index = 0;
        self.nodes.retain_mut(|node| {
            let keep = !replacements.contains_key(&(index as u32));
            index += 1;
            if keep {
                for input in &mut node.inputs {
                    *input = remapped(*input).expect("remaining input keeps its producer");
                }
            }
            keep
        });
        for output in &mut self.outputs {
            output.source = remapped(output.source).expect("published output keeps its producer");
        }
        for constraint in &mut self.constraints {
            constraint.value = remapped(constraint.value).expect("constraint keeps its producer");
        }
        for bindings in [&mut self.bindings, &mut self.document_bindings] {
            bindings.retain(|_, binding| {
                let value = match binding {
                    PendingBinding::Value(value) | PendingBinding::MutableLocal(value) => value,
                    PendingBinding::MutableState(_) => return true,
                };
                let Some(retained) = remapped(*value) else {
                    return false;
                };
                *value = retained;
                true
            });
        }
    }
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
    if node.state.is_some() || contract.interaction != mech_core::ExternalInteraction::Pure {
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
            ("convert", "joined-graphemes", P::JoinedGraphemeSetConversion)
        }
        _ => return None,
    };
    let operation = OperationReference { module_path: Box::new([module.into()]), operation_name: name.into() };
    (primitive(catalog.resident_factory(&operation.module_path, name)?) == Some(expected))
        .then_some(operation)
}
