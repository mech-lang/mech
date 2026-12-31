//! Static symbol projections retain the canonical graph's dependency closure.

use super::*;

/// While building a mixed document the host input and its default occupy
/// different edges. Only the default's dependencies belong to initialization.
/// Node indices follow the same permutations as all other pending references.
#[derive(Default)]
pub(super) struct InputDefaults {
    pub nodes: BTreeSet<usize>,
    pub constraints: BTreeSet<usize>,
    pub outputs: Vec<PendingOutput>,
    pub inputs: Vec<usize>,
}

impl InputDefaults {
    pub fn split(
        self,
        mut live: CanonicalSourceProgram,
    ) -> Result<(CanonicalSourceProgram, CanonicalSourceProgram), SourceSemanticError> {
        let count = live.program.outputs.len() - self.inputs.len();
        let mut init = live.clone();
        // A later input may itself have an earlier input as its default.
        // Resolve the defaults in declaration order, in this projection only.
        let mut replacements = BTreeMap::<u32, SourceValue>::new();
        let replace = |value: &mut SourceValue, replacements: &BTreeMap<u32, SourceValue>| {
            if let SourceValue::Input(input) = value
                && let Some(source) = replacements.get(input)
            {
                *value = source.clone();
            }
        };
        for (ordinal, input) in self.inputs.iter().enumerate() {
            let source = &mut init.program.outputs[count + ordinal].source;
            replace(source, &replacements);
            replacements.insert(*input as u32, source.clone());
        }
        for node in &mut init.program.nodes {
            for input in &mut node.inputs {
                replace(input, &replacements);
            }
        }
        for state in &mut init.program.states {
            if let Some(initializer) = &mut state.initializer {
                replace(initializer, &replacements);
            }
        }
        init.program.constraints = retain(init.program.constraints, &self.constraints);
        for constraint in &mut init.program.constraints {
            for input in &mut constraint.inputs {
                replace(input, &replacements);
            }
        }
        let defaults = (count..init.program.outputs.len()).collect();
        let init = init.retain_output_dependencies(defaults)?;

        // Keep every live operation, including unused fallible work and
        // writes. Strip only the nodes emitted to form input defaults.
        let active = |len, excluded: &BTreeSet<usize>| {
            (0..len)
                .filter(|i| !excluded.contains(i))
                .collect::<BTreeSet<_>>()
        };
        let inputs = (0..live.program.inputs.len()).collect();
        let nodes = active(live.program.nodes.len(), &self.nodes);
        let states = live
            .program
            .states
            .iter()
            .enumerate()
            .filter_map(|(i, state)| nodes.contains(&(state.producer_node as usize)).then_some(i))
            .collect();
        let constraints = active(live.program.constraints.len(), &self.constraints);
        live.program.constraints = retain(live.program.constraints, &constraints);
        let live = live.retain_projection(inputs, nodes, states, (0..count).collect())?;
        Ok((live, init))
    }
}

impl CanonicalSourceProgram {
    pub(super) fn require_outputs(
        &self,
        published: &BTreeSet<String>,
        anchor: SourceSemanticAnchor,
    ) -> Result<(), SourceSemanticError> {
        for name in published {
            if self.named_output(name).is_none() {
                return Err(SourceSemanticError {
                    code: "source-semantics/unknown-published-binding",
                    message: format!("document does not define requested output {name}"),
                    anchor,
                });
            }
        }
        Ok(())
    }

    // Prefer an explicit binding called result to the implicit output.
    // Planning and compute projections must use this same precedence.
    pub(super) fn named_output(&self, name: &str) -> Option<usize> {
        let outputs = &self.program.outputs;
        outputs
            .iter()
            .position(|output| output.interactive_symbol.as_deref() == Some(name))
            .or_else(|| outputs.iter().position(|output| output.name == name))
            .or_else(|| {
                let encoded = crate::encode_interactive_symbol_output_name(name);
                outputs.iter().position(|output| output.name == encoded)
            })
    }

    /// Project the published compute interface to the exact flattened output
    /// paths admitted by the host capability contract.
    ///
    /// Mixed-program lowering first retains each requested path's lexical root
    /// so the complete producer graph can be compiled. This second step walks
    /// canonical composite-pack nodes to publish only the requested physical
    /// leaves. The executable graph is intentionally left intact; only its
    /// public output declarations are projected.
    pub fn project_compute_output_paths(
        mut self,
        paths: &BTreeSet<String>,
    ) -> Result<Self, SourceSemanticError> {
        let mut outputs = Vec::with_capacity(paths.len());
        let mut anchors = Vec::with_capacity(paths.len());
        for path in paths {
            let (root, suffix) = path
                .split_once('.')
                .map_or((path.as_str(), None), |(root, suffix)| (root, Some(suffix)));
            let output_index = self
                .named_output(root)
                .ok_or_else(|| self.unknown_projected_output(path))?;
            let output = &self.program.outputs[output_index];
            let (source, schema) = if let Some(suffix) = suffix {
                self.project_composite_path(output.source, output.schema, suffix, path)?
            } else {
                (output.source, output.schema)
            };
            outputs.push(SourceOutput {
                name: path.clone(),
                interactive_symbol: None,
                source,
                schema,
            });
            anchors.push(self.source_map.outputs[output_index]);
        }
        self.program.outputs = outputs.into_boxed_slice();
        self.source_map.outputs = anchors.into_boxed_slice();
        // Presentation and export routes belong to the unprojected document
        // surface. A compute-region interface publishes only capability-named
        // leaves, so none of those routes may survive with stale output IDs.
        self.document_outputs = Box::new([]);
        self.document_exports = Box::new([]);
        Ok(self)
    }

    fn project_composite_path(
        &self,
        mut source: SourceValue,
        mut schema: SchemaId,
        suffix: &str,
        path: &str,
    ) -> Result<(SourceValue, SchemaId), SourceSemanticError> {
        for segment in suffix.split('.') {
            let index = segment
                .parse::<usize>()
                .ok()
                .filter(|index| index.to_string() == segment)
                .ok_or_else(|| self.unknown_projected_output(path))?;
            let node_index = match source {
                SourceValue::NodeOutput { node, .. } => node,
                SourceValue::State(state) => self
                    .program
                    .states
                    .get(state as usize)
                    .map(|state| state.producer_node)
                    .ok_or_else(|| self.unknown_projected_output(path))?,
                SourceValue::Constant(_) | SourceValue::Input(_) => {
                    return Err(self.unknown_projected_output(path));
                }
            };
            let node = self
                .program
                .nodes
                .get(node_index as usize)
                .ok_or_else(|| self.unknown_projected_output(path))?;
            let crate::SourceNodeBody::Operation { operation, .. } = &node.body else {
                return Err(self.unknown_projected_output(path));
            };
            if operation.module_path.as_ref() != ["core"]
                || operation.operation_name != "composite-pack"
            {
                return Err(self.unknown_projected_output(path));
            }
            let mut inputs = node.inputs.as_ref();
            if inputs.first().is_some_and(|input| {
                self.source_value_schema(*input)
                    .is_some_and(|input_schema| input_schema == schema)
            }) {
                inputs = &inputs[1..];
            }
            source = *inputs
                .get(index)
                .ok_or_else(|| self.unknown_projected_output(path))?;
            schema = self
                .source_value_schema(source)
                .ok_or_else(|| self.unknown_projected_output(path))?;
        }
        Ok((source, schema))
    }

    fn source_value_schema(&self, source: SourceValue) -> Option<SchemaId> {
        match source {
            SourceValue::Constant(constant) => self.constants.get(constant).map(Value::schema),
            SourceValue::Input(input) => self
                .program
                .inputs
                .get(input as usize)
                .map(|input| input.schema),
            SourceValue::State(state) => self
                .program
                .states
                .get(state as usize)
                .map(|state| state.schema),
            SourceValue::NodeOutput {
                node,
                output_ordinal,
            } => match self
                .program
                .nodes
                .get(node as usize)?
                .outputs
                .get(output_ordinal as usize)?
            {
                SourceNodeOutput::Derived { schema } => Some(*schema),
                SourceNodeOutput::State(state) => self
                    .program
                    .states
                    .get(*state as usize)
                    .map(|state| state.schema),
            },
        }
    }

    fn unknown_projected_output(&self, path: &str) -> SourceSemanticError {
        SourceSemanticError {
            code: "source-semantics/unknown-published-binding",
            message: format!("unknown sampled compute output `{path}`"),
            anchor: self
                .source_map
                .outputs
                .first()
                .copied()
                .unwrap_or(SourceSemanticAnchor {
                    document: DocumentId(0),
                    revision: Revision(0),
                    range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
                }),
        }
    }

    /// Select static binding outputs without evaluating unrelated document work.
    /// Dependencies, state writers and integrity constraints retain their existing
    /// semantics; this only removes nodes outside the selected dependency graph.
    pub fn retain_static_outputs(
        self,
        names: &BTreeSet<String>,
    ) -> Result<Self, SourceSemanticError> {
        let mut selected = BTreeSet::new();
        for name in names {
            let output =
                self.named_output(name).ok_or_else(|| SourceSemanticError {
                    code: "source-semantics/unknown-published-binding",
                    message: format!("document does not publish requested output {name}"),
                    anchor: self.source_map.outputs.first().copied().unwrap_or(
                        SourceSemanticAnchor {
                            document: DocumentId(0),
                            revision: Revision(0),
                            range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
                        },
                    ),
                })?;
            selected.insert(output);
        }
        self.retain_output_dependencies(selected)
    }

    fn retain_output_dependencies(
        self,
        selected: BTreeSet<usize>,
    ) -> Result<Self, SourceSemanticError> {
        let mut pending = selected
            .iter()
            .map(|index| self.program.outputs[*index].source.clone())
            .chain(
                self.program
                    .constraints
                    .iter()
                    .flat_map(|constraint| constraint.inputs.iter().cloned()),
            )
            .collect::<Vec<_>>();
        let mut inputs = BTreeSet::new();
        let mut nodes = BTreeSet::new();
        let mut states = BTreeSet::new();
        while let Some(value) = pending.pop() {
            match value {
                SourceValue::Input(input) => {
                    inputs.insert(input as usize);
                }
                SourceValue::NodeOutput { node, .. } if nodes.insert(node as usize) => {
                    let node = &self.program.nodes[node as usize];
                    pending.extend(node.inputs.iter().cloned());
                    pending.extend(node.outputs.iter().filter_map(|output| match output {
                        SourceNodeOutput::State(state) => Some(SourceValue::State(*state)),
                        SourceNodeOutput::Derived { .. } => None,
                    }));
                }
                SourceValue::State(state) if states.insert(state as usize) => {
                    let state = &self.program.states[state as usize];
                    pending.extend(state.initializer.iter().cloned());
                    pending.push(SourceValue::NodeOutput {
                        node: state.producer_node,
                        output_ordinal: state.producer_output_ordinal,
                    });
                }
                _ => {}
            }
        }
        self.retain_projection(inputs, nodes, states, selected)
    }

    fn retain_projection(
        mut self,
        inputs: BTreeSet<usize>,
        nodes: BTreeSet<usize>,
        states: BTreeSet<usize>,
        selected: BTreeSet<usize>,
    ) -> Result<Self, SourceSemanticError> {
        let input_ids = inputs
            .iter()
            .enumerate()
            .map(|(new, old)| (*old as u32, new as u32))
            .collect::<BTreeMap<_, _>>();
        let node_ids = nodes
            .iter()
            .enumerate()
            .map(|(new, old)| (*old as u32, new as u32))
            .collect::<BTreeMap<_, _>>();
        let state_ids = states
            .iter()
            .enumerate()
            .map(|(new, old)| (*old as u32, new as u32))
            .collect::<BTreeMap<_, _>>();
        let output_ids = selected
            .iter()
            .enumerate()
            .map(|(new, old)| (*old as u32, new as u32))
            .collect::<BTreeMap<_, _>>();
        let remap = |value: &mut SourceValue| match value {
            SourceValue::NodeOutput { node, .. } => *node = node_ids[node],
            SourceValue::State(state) => *state = state_ids[state],
            SourceValue::Input(input) => *input = input_ids[input],
            _ => {}
        };
        self.output_keys = self
            .output_keys
            .into_iter()
            .filter_map(|(old, key)| Some((*output_ids.get(&old)?, key)))
            .collect();
        self.state_keys = self
            .state_keys
            .into_iter()
            .filter_map(|(old, key)| Some((*state_ids.get(&old)?, key)))
            .collect();
        self.trigger_keys = self
            .trigger_keys
            .into_iter()
            .filter_map(|(old, key)| Some((*node_ids.get(&old)?, key)))
            .collect();
        self.callback_selectors = self
            .callback_selectors
            .into_iter()
            .filter_map(|(old, key)| Some((*state_ids.get(&old)?, key)))
            .collect();
        for (index, input) in self.program.inputs.iter().enumerate() {
            if !inputs.contains(&index) {
                self.observation_units.remove(&input.name);
            }
        }
        self.program.inputs = retain(self.program.inputs, &inputs);
        self.source_map.inputs = retain(self.source_map.inputs, &inputs);
        self.program.nodes = retain(self.program.nodes, &nodes);
        self.program.requirements =
            retain_node_requirements(&mut self.program.nodes, &self.program.requirements).map_err(
                |error| SourceSemanticError {
                    code: "source-semantics/invalid-static-requirements",
                    message: format!("retained static requirement table is invalid: {error:?}"),
                    anchor: self.source_map.outputs.first().copied().unwrap_or(
                        SourceSemanticAnchor {
                            document: DocumentId(0),
                            revision: Revision(0),
                            range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
                        },
                    ),
                },
            )?;
        self.contracts = retain(self.contracts, &nodes);
        self.source_map.nodes = retain(self.source_map.nodes, &nodes);
        self.program.states = retain(self.program.states, &states);
        self.program.outputs = retain(self.program.outputs, &selected);
        self.source_map.outputs = retain(self.source_map.outputs, &selected);
        for node in &mut self.program.nodes {
            for input in &mut node.inputs {
                remap(input);
            }
            for output in &mut node.outputs {
                if let SourceNodeOutput::State(state) = output {
                    *state = state_ids[state];
                }
            }
        }
        for state in &mut self.program.states {
            state.producer_node = node_ids[&state.producer_node];
            if let Some(initializer) = &mut state.initializer {
                remap(initializer);
            }
        }
        for output in &mut self.program.outputs {
            remap(&mut output.source);
        }
        for constraint in &mut self.program.constraints {
            for input in &mut constraint.inputs {
                remap(input);
            }
        }
        self.document_outputs = self
            .document_outputs
            .into_vec()
            .into_iter()
            .filter_map(|mut output| {
                output.output = *output_ids.get(&output.output)?;
                Some(output)
            })
            .collect();
        self.document_exports = self
            .document_exports
            .into_vec()
            .into_iter()
            .filter_map(|mut output| {
                output.output = *output_ids.get(&output.output)?;
                Some(output)
            })
            .collect();
        Ok(self)
    }
}

fn retain_node_requirements(
    nodes: &mut [SourceNode],
    requirements: &crate::ApplicationRequirementTable,
) -> Result<crate::ApplicationRequirementTable, crate::ArtifactBuildError> {
    let retained = nodes
        .iter()
        .filter_map(|node| match &node.body {
            crate::SourceNodeBody::Operation {
                requirement: Some(requirement),
                ..
            } => Some(requirement.get()),
            crate::SourceNodeBody::Operation {
                requirement: None, ..
            }
            | crate::SourceNodeBody::Match(_)
            | crate::SourceNodeBody::Activation(_)
            | crate::SourceNodeBody::Comprehension(_)
            | crate::SourceNodeBody::Iteration(_)
            | crate::SourceNodeBody::Fsm(_)
            | crate::SourceNodeBody::Trigger(_) => None,
        })
        .collect::<BTreeSet<_>>();
    let remap = retained
        .iter()
        .enumerate()
        .map(|(new, old)| (*old, mech_core::ApplicationRequirementId::new(new as u32)))
        .collect::<BTreeMap<_, _>>();
    let entries = retained
        .iter()
        .map(|old| {
            requirements
                .get(mech_core::ApplicationRequirementId::new(*old))
                .expect("canonical source node references a known requirement")
                .clone()
        })
        .collect::<Vec<_>>();

    for node in nodes {
        let crate::SourceNodeBody::Operation {
            requirement: Some(requirement),
            ..
        } = &mut node.body
        else {
            continue;
        };
        *requirement = remap[&requirement.get()];
    }

    crate::ApplicationRequirementTable::from_canonical_entries(entries)
}

fn retain<T>(items: Box<[T]>, selected: &BTreeSet<usize>) -> Box<[T]> {
    items
        .into_vec()
        .into_iter()
        .enumerate()
        .filter_map(|(index, item)| selected.contains(&index).then_some(item))
        .collect()
}

#[cfg(test)]
mod requirement_projection_tests {
    use super::*;

    fn requirement(path: &str) -> mech_core::ApplicationRequirement {
        mech_core::ApplicationRequirement::Resource(mech_core::ExecutionResourceRequest {
            base_uri: "test://context".to_owned(),
            path: path.to_owned(),
            context_name: "context".to_owned(),
            operation: "read".to_owned(),
            intent: mech_core::ResourceIntent::Read,
            delivery: mech_core::ResourceDelivery::Snapshot,
        })
    }

    #[test]
    fn retained_nodes_prune_and_remap_application_requirements() {
        let mut entries = vec![requirement("discarded"), requirement("retained")];
        entries.sort_by(mech_core::compare_application_requirements);
        let requirements =
            crate::ApplicationRequirementTable::from_canonical_entries(entries).unwrap();
        let retained_old = requirements
            .iter()
            .find_map(|(id, requirement)| {
                matches!(
                    requirement,
                    mech_core::ApplicationRequirement::Resource(request)
                        if request.path == "retained"
                )
                .then_some(id)
            })
            .unwrap();
        let mut nodes = vec![SourceNode {
            body: crate::SourceNodeBody::Operation {
                operation: OperationReference {
                    module_path: vec!["resource".to_owned(), "read".to_owned()].into_boxed_slice(),
                    operation_name: "read".to_owned(),
                },
                requirement: Some(retained_old),
            },
            inputs: Box::new([]),
            outputs: Box::new([]),
        }];

        let retained = retain_node_requirements(&mut nodes, &requirements).unwrap();
        assert_eq!(retained.len(), 1);
        assert!(matches!(
            retained.get(mech_core::ApplicationRequirementId::new(0)),
            Some(mech_core::ApplicationRequirement::Resource(request))
                if request.path == "retained"
        ));
        let crate::SourceNodeBody::Operation {
            requirement: Some(requirement),
            ..
        } = &nodes[0].body
        else {
            panic!("expected retained resource operation")
        };
        assert_eq!(requirement.get(), 0);
    }
}
