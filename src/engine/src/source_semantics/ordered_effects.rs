//! Order fallible expressions and provider operations in the existing graph.
//! A control block is pure. A resource site is always a graph node. Split
//! at the actual sites, after specialization, even inside a single call.
use super::*;

type Result<T> = std::result::Result<T, SourceSemanticError>;

#[derive(Clone, Copy)]
pub(super) enum Region {
    Activation(PendingValue),
    Guard(PendingValue),
    Sequence,
}

impl SemanticBuilder {
    pub(super) fn selector_guard(
        &mut self,
        selector: PendingValue,
        target: usize,
        parent: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let yes = parent
            .unwrap_or_else(|| self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true)));
        let no = self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
        let case = self.index_pattern(target);
        self.conditional_edge(selector, case, yes, no, syntax)
    }

    /// Select already emitted edges. The test is pure. Observable work
    /// stays in its original, conditionally evaluated region.
    pub(super) fn conditional_edge(
        &mut self,
        subject: PendingValue,
        pattern: crate::MatchPattern<usize, SchemaDraft>,
        matched: PendingValue,
        otherwise: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        if matches!(pattern, crate::MatchPattern::Wildcard) {
            return Ok(matched);
        }
        self.case_values(
            subject,
            [pattern, crate::MatchPattern::Wildcard],
            syntax,
            |_, i| Ok([matched, otherwise][i]),
        )
    }

    fn index_pattern(&mut self, index: usize) -> crate::MatchPattern<usize, SchemaDraft> {
        let PendingValue::Constant(c) =
            self.constant_exact(SchemaBody::Index, ValueDataDraft::Index(index as u64 + 1))
        else {
            unreachable!()
        };
        crate::MatchPattern::Literal(c)
    }

    pub(super) fn select_cases(
        &mut self,
        selector: PendingValue,
        count: usize,
        syntax: &SyntaxNode,
        body: impl FnMut(&mut Self, usize) -> Result<PendingValue>,
    ) -> Result<PendingValue> {
        let mut cases = Vec::with_capacity(count);
        for i in 0..count {
            cases.push(if i + 1 == count {
                crate::MatchPattern::Wildcard
            } else {
                self.index_pattern(i)
            });
        }
        self.case_values(selector, cases, syntax, body)
    }

    pub(super) fn case_values(
        &mut self,
        selector: PendingValue,
        cases: impl IntoIterator<Item = crate::MatchPattern<usize, SchemaDraft>>,
        syntax: &SyntaxNode,
        mut build: impl FnMut(&mut Self, usize) -> Result<PendingValue>,
    ) -> Result<PendingValue> {
        let mut inputs = vec![selector];
        let mut captures = Vec::new();
        let mut arms = Vec::new();
        let mut output = None;
        self.begin_control_tree();
        for (i, pattern) in cases.into_iter().enumerate() {
            let (body, schema) = self.control_block_with(
                syntax,
                &pattern,
                &BTreeMap::new(),
                selector,
                &mut inputs,
                &mut captures,
                |b| build(b, i),
            )?;
            if output.as_ref().is_some_and(|previous| previous != &schema) {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "selector targets have different physical result schemas".into(),
                ));
            }
            output = Some(schema);
            arms.push(PendingMatchArm {
                pattern,
                guard: None,
                body,
            });
        }
        let schema = output.ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "missing selector cases".into(),
            )
        })?;
        Ok(self.push_selected(None, inputs, captures, arms, schema, syntax))
    }

    /// The disabled branch only supplies storage to an unselected capture or
    /// dormant requirement. Never execute its conversion or invoke the host.
    pub(super) fn inactive_edge(
        &mut self,
        schema: &SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        fn storage(body: &SchemaBody) -> Option<ValueDataDraft> {
            Some(match body {
                SchemaBody::String => ValueDataDraft::String(String::new()),
                SchemaBody::Bool => ValueDataDraft::Bool(false),
                SchemaBody::Index => ValueDataDraft::Index(1),
                SchemaBody::Tuple(items) => {
                    ValueDataDraft::Tuple(items.iter().map(storage).collect::<Option<_>>()?)
                }
                _ => scalar_data(builtin_schema_for_body(body)?, "0")?,
            })
        }
        let data = storage(&schema.body).ok_or_else(|| SourceSemanticError {
            code: "source-semantics/unsupported-control-capture",
            message: format!("no inactive storage for {:?}", schema.body),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })?;
        Ok(self.constant_draft(schema.clone(), data))
    }

    /// Emit the body exactly once. Pending nodes have local indices until
    /// captures are resolved. Carry only values used across a boundary.
    pub(super) fn ordered_region(
        &mut self,
        region: Region,
        syntax: &SyntaxNode,
        build: impl FnOnce(&mut Self) -> Result<PendingValue>,
    ) -> Result<PendingValue> {
        self.begin_control_tree();
        let first = self.next_control_block;
        let start = self.nodes.len();
        self.control_depth += 1;
        let result = build(self);
        self.control_depth -= 1;
        let nodes = self.nodes.split_off(start);
        self.next_control_block = first;
        let result = result?;
        let local = |v: PendingValue| match v {
            PendingValue::Node(id) => (id as usize).checked_sub(start),
            _ => None,
        };
        let count = nodes.len();
        let mut through = vec![0; count];
        // Keep a selector test feeding a guarded resource site visible to
        // activation's capacity proof. Only the payload is trigger-gated.
        // Giving the predicate a second activation would make a forwarded
        // result and its predicate compete to schedule the same effect.
        let mut predicates = BTreeSet::new();
        for (i, node) in nodes.iter().enumerate() {
            if let PendingNodeBody::Operation {
                requirement: Some(mech_core::ApplicationRequirement::Resource(_)),
                ..
            } = &node.body
                && let [_, guard] = node.inputs.as_slice()
                && let Some(id) = local(*guard)
                && let PendingNodeBody::Match(test) = &nodes[id].body
                && test
                    .arms
                    .iter()
                    .all(|arm| arm.guard.is_none() && arm.body.operations.is_empty())
            {
                predicates.insert(id);
            }
            for n in node.inputs.iter().copied().filter_map(local) {
                through[n] = i;
            }
        }
        if let Some(n) = local(result) {
            through[n] = count;
        }
        let mut edges = vec![None; count];
        let resolve = |edges: &[Option<PendingValue>], v| -> Result<PendingValue> {
            let Some(n) = local(v) else { return Ok(v) };
            edges[n].ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "missing value across an ordered graph boundary".into(),
                )
            })
        };
        let mut nodes = nodes.into_iter().enumerate().peekable();
        while let Some(&(at, _)) = nodes.peek() {
            let mut batch = Vec::new();
            while let Some((i, mut node)) =
                nodes.next_if(|(i, n)| !outer_node(n) && !predicates.contains(i))
            {
                for value in &mut node.inputs {
                    *value = resolve(&edges, *value)?;
                }
                edges[i] = Some(PendingValue::Node((self.nodes.len() + batch.len()) as u32));
                batch.push(node);
            }
            let end = at + batch.len();
            if !batch.is_empty() {
                let last = end == count;
                let live = (at..end).filter(|&i| through[i] >= end).collect::<Vec<_>>();
                let outgoing = if last {
                    vec![resolve(&edges, result)?]
                } else {
                    live.iter().map(|&i| edges[i].unwrap()).collect()
                };
                let output = self.region_values(region, syntax, batch, outgoing, last)?;
                if last {
                    return Ok(output);
                }
                for (pos, i) in live.into_iter().enumerate() {
                    let key = self
                        .constant_exact(SchemaBody::Index, ValueDataDraft::Index(pos as u64 + 1));
                    edges[i] = Some(self.select_values(output, vec![Some(key)], syntax)?);
                }
            }
            if let Some((i, mut node)) = nodes.next() {
                for value in &mut node.inputs {
                    *value = resolve(&edges, *value)?;
                }
                if let PendingNodeBody::Activation(m) | PendingNodeBody::Match(m) = &mut node.body {
                    number_match(m, &mut 0);
                }
                edges[i] = Some(PendingValue::Node(self.nodes.len() as u32));
                self.nodes.push(node);
            }
        }
        resolve(&edges, result)
    }

    fn region_values(
        &mut self,
        region: Region,
        syntax: &SyntaxNode,
        batch: Vec<PendingNode>,
        outgoing: Vec<PendingValue>,
        last: bool,
    ) -> Result<PendingValue> {
        use crate::MatchPattern;
        let subject = match region {
            Region::Activation(trigger) | Region::Guard(trigger) => trigger,
            Region::Sequence => self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true)),
        };
        let mut inputs = vec![subject];
        let mut captures = Vec::new();
        let mut pattern = MatchPattern::Wildcard;
        if matches!(region, Region::Guard(_)) {
            let PendingValue::Constant(yes) =
                self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true))
            else {
                unreachable!()
            };
            pattern = MatchPattern::Literal(yes);
        }
        self.begin_control_tree();
        let (mut body, schema) = self.control_block_with(
            syntax,
            &pattern,
            &BTreeMap::new(),
            subject,
            &mut inputs,
            &mut captures,
            |builder| {
                builder.nodes.extend(batch);
                if last {
                    Ok(outgoing[0])
                } else {
                    builder.pack_activation_values(outgoing, syntax)
                }
            },
        )?;
        // The nested blocks were built before their enclosing pure region.
        // Number the final tree in the same order as the artifact validator.
        self.next_control_block = body.id.0;
        number_block(&mut body, &mut self.next_control_block);
        let mut arms = vec![PendingMatchArm {
            pattern,
            guard: None,
            body,
        }];
        if matches!(region, Region::Guard(_)) {
            let idle = self.inactive_edge(&schema, syntax)?;
            let pattern = MatchPattern::Wildcard;
            let (body, _) = self.control_block_with(
                syntax,
                &pattern,
                &BTreeMap::new(),
                subject,
                &mut inputs,
                &mut captures,
                |_| Ok(idle),
            )?;
            arms.push(PendingMatchArm {
                pattern,
                guard: None,
                body,
            });
        }
        Ok(self.push_selected(
            matches!(region, Region::Activation(_)).then_some("tick"),
            inputs,
            captures,
            arms,
            schema,
            syntax,
        ))
    }
}

fn outer_node(node: &PendingNode) -> bool {
    matches!(
        node.body,
        PendingNodeBody::Activation(_)
            | PendingNodeBody::Operation {
                requirement: Some(_),
                ..
            }
    )
}

fn number_match(control: &mut PendingMatch, next: &mut u32) {
    for arm in &mut control.arms {
        for block in arm.guard.iter_mut().chain(core::iter::once(&mut arm.body)) {
            number_block(block, next);
        }
    }
}

fn number_block(block: &mut PendingControlBlock, next: &mut u32) {
    block.id = crate::ControlBlockId(*next);
    *next += 1;
    for operation in &mut block.operations {
        number_operation(&mut operation.body, next);
    }
}

fn number_operation(op: &mut PendingControlOperationBody, next: &mut u32) {
    match op {
        PendingControlOperationBody::Match(control) => number_match(control, next),
        PendingControlOperationBody::Iteration(iter) => number_block(&mut iter.body, next),
        PendingControlOperationBody::Comprehension(comp) => {
            comp.id = crate::ControlBlockId(*next);
            *next += 1;
            for step in &mut comp.steps {
                if let comprehension::PendingComprehensionStep::Operation(operation) = step {
                    number_operation(&mut operation.body, next);
                }
            }
        }
        PendingControlOperationBody::Operation { .. }
        | PendingControlOperationBody::Recur(_)
        | PendingControlOperationBody::Assert
        | PendingControlOperationBody::Suspend
        | PendingControlOperationBody::Publish => {}
    }
}

impl SemanticBuilder {
    /// Each terminal branch has a real activation dependency. The control
    /// captures are pure graph producers, evaluated on demand. The gate
    /// protects the state write or send that consumes the result.
    pub(super) fn event_value(
        &mut self,
        event: &str,
        trigger: PendingValue,
        value: PendingValue,
        pack: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let mut inputs = vec![trigger];
        let mut captures = Vec::new();
        self.begin_control_tree();
        let pattern = crate::MatchPattern::Wildcard;
        let (block, schema) = self.control_block_with(
            syntax,
            &pattern,
            &BTreeMap::new(),
            trigger,
            &mut inputs,
            &mut captures,
            |b| {
                if pack {
                    b.pack_activation_values(vec![value], syntax)
                } else {
                    Ok(value)
                }
            },
        )?;
        let output = self.push_selected(
            Some(event),
            inputs,
            captures,
            vec![PendingMatchArm {
                pattern,
                guard: None,
                body: block,
            }],
            schema,
            syntax,
        );
        if pack {
            let index = self.constant_exact(SchemaBody::Index, ValueDataDraft::Index(1));
            self.select_values(output, vec![Some(index)], syntax)
        } else {
            Ok(output)
        }
    }

    pub(super) fn push_selected(
        &mut self,
        event: Option<&str>,
        inputs: Vec<PendingValue>,
        captures: Vec<(u16, PendingSchema, bool)>,
        arms: Vec<PendingMatchArm>,
        schema: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> PendingValue {
        let index = self.nodes.len() as u32;
        let control = PendingMatch {
            partial: false,
            captures,
            arms,
        };
        let role = if event.is_some() {
            "activation"
        } else {
            "match"
        };
        self.nodes.push(PendingNode {
            body: if event.is_some() {
                PendingNodeBody::Activation(control)
            } else {
                PendingNodeBody::Match(control)
            },
            inputs,
            schema: schema.into(),
            inferable_projection: false,
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: role.into(),
                role,
                detail: event.map(str::to_owned),
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        PendingValue::Node(index)
    }
}
