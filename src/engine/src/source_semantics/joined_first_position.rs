//! Replace a private membership row and its first-element read with a search.
//! The constant range and its unconditional last candidate preserve bounds
//! and ensure that the original read always succeeds.
use super::*;
use crate::intrinsics::text_graphemes::joined_position_probes;
use crate::resident::collection_reductions::{CountKeyKind, unrestricted_row};
use crate::resident::native_factory_linkage::linkage;
use crate::resident::numeric::linkage_factories::NUMERIC_LOGIC_OR;
use comprehension::{
    PendingCollectionValue as V, PendingComprehensionOperation as Call,
    PendingComprehensionStep as Step,
};

const U64: SchemaBody = SchemaBody::UnsignedInteger(IntegerWidth::W64);

struct FirstPosition {
    head: usize,
    positions: u32,
    set: u32,
    length: u32,
    count: u64,
    text: PendingValue,
    order: PendingValue,
}

impl SemanticBuilder {
    pub(super) fn fuse_joined_first_positions(&mut self) {
        let Some(catalog) = self.function_catalog.as_ref() else {
            return;
        };
        let operation = OperationReference {
            module_path: Box::new(["text".into()]),
            operation_name: "joined-first-position".into(),
        };
        let Some(factory) =
            catalog.resident_factory(&operation.module_path, &operation.operation_name)
        else {
            return;
        };
        if primitive(factory) != Some(P::JoinedFirstPosition) {
            return;
        }
        let contract =
            mech_core::maintained_operation_contract("text/joined-first-position", 2, false)
                .expect("joined position search has a maintained contract");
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
        let rewrites = (0..self.nodes.len())
            .filter_map(|index| self.first_joined_position(catalog, &reads, index))
            .collect::<Vec<_>>();
        if rewrites.is_empty() {
            return;
        }
        let mut replacements = BTreeMap::new();
        for rewrite in rewrites {
            let head = &mut self.nodes[rewrite.head];
            head.body = PendingNodeBody::Operation {
                operation: operation.clone(),
                contract: Some(contract.clone()),
                requirement: None,
                facts: Default::default(),
            };
            head.inputs = vec![rewrite.text, rewrite.order];
            replacements.insert(rewrite.positions, None);
            replacements.insert(rewrite.set, None);
            if !replacements.contains_key(&rewrite.length) {
                let length = self.constant_exact(U64, ValueDataDraft::U64(rewrite.count));
                replacements.insert(rewrite.length, Some(length));
            }
        }
        self.replace_pending_nodes(replacements);
    }

    fn first_joined_position(
        &self,
        catalog: &FunctionCatalog,
        reads: &[u32],
        head: usize,
    ) -> Option<FirstPosition> {
        let reader = self.nodes.get(head)?;
        let [
            PendingValue::Node(positions),
            PendingValue::Constant(ordinal),
        ] = reader.inputs[..]
        else {
            return None;
        };
        if reader.schema.body != U64
            || root_primitive(catalog, reader) != Some(P::StringScalarAccess)
            || !ordinal_is_first(&self.constants.get(ordinal)?.data)
            || reads[positions as usize] != 1
        {
            return None;
        }
        let row = self.nodes.get(positions as usize)?;
        let PendingNodeBody::Comprehension(control) = &row.body else {
            return None;
        };
        if control.kind != crate::ComprehensionKind::Matrix
            || row.state.is_some()
            || !unrestricted_row(&row.schema.finalize_ref().ok()?, CountKeyKind::U64)
        {
            return None;
        }
        let [
            Step::Operation(range),
            Step::Generator {
                source: V::Local(range_local),
                pattern: crate::CollectionPattern::Bind { local, schema },
            },
            Step::Operation(at_end),
            Step::Operation(select),
            Step::Operation(contains),
            Step::Operation(either),
            Step::Filter(filter),
        ] = control.steps.as_ref()
        else {
            return None;
        };
        let &[V::Constant(start), end @ V::Input(length_input)] = range.inputs.as_ref() else {
            return None;
        };
        let &[V::Constant(order), selector] = select.inputs.as_ref() else {
            return None;
        };
        let &[member, V::Input(set_input)] = contains.inputs.as_ref() else {
            return None;
        };
        let index = V::Local(*local);
        if range.local != *range_local
            || schema.body != U64
            || !unrestricted_row(&range.schema.finalize_ref().ok()?, CountKeyKind::U64)
            || !matches!(self.constants.get(start)?.data, ValueDataDraft::U64(1))
            || control.yield_value != index
            || selector != index
            || member != V::Local(select.local)
            || *filter != V::Local(either.local)
            || select.schema.body != SchemaBody::String
            || [at_end, contains, either]
                .iter()
                .any(|call| call.schema.body != SchemaBody::Bool)
            || !binary_inputs(at_end, index, end)
            || !binary_inputs(either, V::Local(at_end.local), V::Local(contains.local))
            || call_factory(catalog, range).and_then(primitive) != Some(P::RangeInclusive)
            || call_factory(catalog, at_end).and_then(primitive) != Some(P::StringEqual)
            || call_factory(catalog, select).and_then(primitive) != Some(P::StringScalarAccess)
            || call_factory(catalog, contains).and_then(primitive) != Some(P::SetContains)
            || call_factory(catalog, either).and_then(linkage)?.rust_path()
                != NUMERIC_LOGIC_OR.rust_path()
        {
            return None;
        }
        let ValueDataDraft::String(probe_order) = &self.constants.get(order)?.data else {
            return None;
        };
        joined_position_probes(probe_order)?;
        let order = PendingValue::Constant(order);
        let PendingValue::Node(length) = *row.inputs.get(usize::from(length_input))? else {
            return None;
        };
        let length_node = self.nodes.get(length as usize)?;
        if root_primitive(catalog, length_node) != Some(P::SequenceLength)
            || length_node.inputs != [order]
            || length_node.schema.body != U64
        {
            return None;
        }
        let PendingValue::Node(set) = *row.inputs.get(usize::from(set_input))? else {
            return None;
        };
        let set_node = self.nodes.get(set as usize)?;
        let &[text] = set_node.inputs.as_slice() else {
            return None;
        };
        if reads[set as usize] != 1
            || root_primitive(catalog, set_node) != Some(P::JoinedGraphemeSetConversion)
            || !crate::resident::set_conversion::supports_grapheme_set_target(
                &set_node.schema.finalize_ref().ok()?,
            )
            || self.schema_draft(text).ok()?.body != SchemaBody::String
        {
            return None;
        }
        Some(FirstPosition {
            head,
            positions,
            set,
            length,
            count: probe_order.len() as u64,
            text,
            order,
        })
    }
}

fn ordinal_is_first(value: &ValueDataDraft) -> bool {
    match value {
        ValueDataDraft::U64(1) | ValueDataDraft::I64(1) => true,
        ValueDataDraft::F64(bits) => bits.to_f64() == 1.0,
        _ => false,
    }
}

fn binary_inputs(call: &Call, left: V, right: V) -> bool {
    *call.inputs == [left, right] || *call.inputs == [right, left]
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

fn root_primitive(catalog: &FunctionCatalog, node: &PendingNode) -> Option<P> {
    let PendingNodeBody::Operation {
        operation,
        contract: Some(contract),
        ..
    } = &node.body
    else {
        return None;
    };
    if !maintained_contract_matches(operation, node.inputs.len(), &node.schema.body, contract) {
        return None;
    }
    catalog_primitive(catalog, node)
}

fn call_factory<'a>(
    catalog: &'a FunctionCatalog,
    call: &Call,
) -> Option<&'a mech_core::ResidentKernelFactoryEntry> {
    let PendingControlOperationBody::Operation {
        operation,
        contract,
    } = &call.body
    else {
        return None;
    };
    if !maintained_contract_matches(operation, call.inputs.len(), &call.schema.body, contract) {
        return None;
    }
    catalog.resident_factory(&operation.module_path, &operation.operation_name)
}
