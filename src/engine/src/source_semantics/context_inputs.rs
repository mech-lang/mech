//! Resolve provider demands on retained Platform names before the host plans
//! a read. A context parameter denotes a view, never a global of the same name.
use super::*;
use mech_core::{ResourceIntent, type_system::kind::Access};
use mech_syntax::document::{ApplicationStageSyntax, ContextSendSyntax, PrefixedContextPathSyntax};

/// Passing a view requires authority over the whole declared view. Only
/// operations reachable through that argument request a provider observation.
pub enum CanonicalContextRequirement {
    View {
        context: String,
        required: Vec<Access>,
    },
    Operation {
        context: String,
        path: String,
        intent: ResourceIntent,
        operation: Option<String>,
    },
}

#[derive(Default)]
struct Signature {
    parameters: Vec<String>,
    views: BTreeMap<String, Vec<Access>>,
}

impl Signature {
    fn collect(function: &SyntaxNode) -> Result<Self, SourceSemanticError> {
        let mut signature = Self::default();
        for Formal {
            name,
            annotation,
            context,
        } in checked_formals(function)?
        {
            if context {
                signature
                    .views
                    .insert(name.clone(), context_view(&annotation)?);
            }
            signature.parameters.push(name);
        }
        Ok(signature)
    }
}

fn context_view(annotation: &KindAnnotationSyntax) -> Result<Vec<Access>, SourceSemanticError> {
    let error = |message| {
        callable_error(
            annotation.syntax(),
            "source-semantics/context-view",
            message,
        )
    };
    #[cfg(feature = "compiler")]
    {
        use mech_core::type_system::kind::{Kind, Kinds};
        let kind = Kinds::new("")
            .resolve(&node_text(annotation.syntax())?)
            .map_err(error)?;
        match kind {
            Kind::Context(view) => Ok(view),
            _ => Err(error("a context parameter requires a context kind".into())),
        }
    }
    #[cfg(not(feature = "compiler"))]
    Err(error("context parameters require the kind compiler".into()))
}

enum Use {
    Operation(String, ResourceIntent, Option<String>),
    Forward(String, String),
}

#[derive(Default)]
struct Uses {
    roots: Vec<(String, Use)>,
    parameters: BTreeMap<(String, String), Vec<Use>>,
}

impl Uses {
    fn record(&mut self, scope: &str, target: String, usage: Use) {
        if scope.is_empty() {
            self.roots.push((target, usage));
        } else {
            self.parameters
                .entry((scope.into(), target))
                .or_default()
                .push(usage);
        }
    }
}

fn operation(
    path: &PrefixedContextPathSyntax,
    intent: ResourceIntent,
    scope: &str,
    signatures: &BTreeMap<String, Signature>,
    uses: &mut Uses,
    records: &mut ContextRecords,
) -> Result<(), SourceSemanticError> {
    let name = required_child(path.context(), path.syntax(), "a context")?;
    let name = node_text(name.syntax())?;
    let address = required_child(path.address(), path.syntax(), "a path")?;
    let address = node_text(address.syntax())?;
    let operation = if let Some(signature) = signatures.get(scope) {
        let op = match intent {
            ResourceIntent::Read => ":read",
            ResourceIntent::Consume => ":consume",
            ResourceIntent::Assign | ResourceIntent::Send => ":write",
        };
        let view = signature
            .views
            .get(&name)
            .ok_or_else(|| context_value_error(path.syntax()))?;
        let access = view
            .iter()
            .filter(|a| {
                a.operation == op
                    && mech_core::type_system::context_path::path_covers(&a.path, &address)
            })
            .max_by_key(|a| a.path.len())
            .ok_or_else(|| {
                callable_error(
                    path.syntax(),
                    "source-semantics/context-view",
                    format!("parameter @{name} does not permit {op}({address})"),
                )
            })?;
        #[cfg(feature = "compiler")]
        if let Some(payload) = &access.payload {
            // A physical schema alone cannot witness a unit or interval.
            if typed_calls::aggregates::storage_key(payload).is_some() {
                return Err(callable_error(
                    path.syntax(),
                    "source-semantics/context-payload",
                    format!("missing semantic payload evidence for @{name}/{address}"),
                ));
            }
            records.payloads.insert(
                SourceSemanticAnchor::for_node(path.syntax()),
                SemanticBuilder::checked_payload_schema(payload, path.syntax())?,
            );
        }
        #[cfg(not(feature = "compiler"))]
        let _ = (records, access);
        Some(op[1..].to_owned())
    } else {
        None
    };
    uses.record(scope, name, Use::Operation(address, intent, operation));
    Ok(())
}

fn call_inputs(
    syntax: &SyntaxNode,
    scope: &str,
    signatures: &BTreeMap<String, Signature>,
    uses: &mut Uses,
    records: &mut ContextRecords,
    arguments: &mut BTreeSet<mech_syntax::document::TextSize>,
) -> Result<(), SourceSemanticError> {
    let direct = FunctionCallSyntax::cast(syntax.clone());
    let stage = ApplicationStageSyntax::cast(syntax.clone());
    let function = match (&direct, &stage) {
        (Some(call), _) => call.function(),
        (_, Some(stage)) => stage.function(),
        _ => return Ok(()),
    };
    let name = required_child(function, syntax, "a function name")?;
    let name = node_text(name.syntax())?;
    let Some(signature) = signatures.get(&name) else {
        return Ok(());
    };
    if signature.views.is_empty()
        || signatures
            .get(scope)
            .is_some_and(|caller| caller.parameters.contains(&name))
    {
        return Ok(());
    }
    let (names, values) = if let Some(call) = direct {
        let (names, values) = call_arguments(call.arguments().as_ref(), false)?;
        (
            names.into_boxed_slice(),
            values.into_iter().map(Some).collect::<Vec<_>>(),
        )
    } else {
        let args = application::application_arguments(&stage.expect("application stage"))?;
        (args.names, args.values)
    };
    let order = crate::source_semantics::ArgumentOrder::resolve(
        &name,
        signature.parameters.iter().map(|n| Some(n.as_str())),
        &names,
    )
    .map_err(|(code, message)| callable_error(syntax, code, message))?;
    let mut actuals = BTreeMap::new();
    for (index, value) in values.iter().enumerate() {
        let formal = &signature.parameters[order.parameter(index)];
        let Some(required) = signature.views.get(formal) else {
            continue;
        };
        let actual = context_argument(formal, value.as_ref(), syntax)?;
        let site = value.as_ref().map_or(syntax, AstNode::syntax);
        arguments.insert(site.range().start);
        if let Some(caller) = signatures.get(scope)
            && !caller.views.get(&actual).is_some_and(|provided| {
                required
                    .iter()
                    .all(|access| provided.iter().any(|grant| grant.covers(access)))
            })
        {
            return Err(callable_error(
                site,
                "source-semantics/context-view",
                format!("@{actual} cannot provide the view of {name} parameter @{formal}"),
            ));
        }
        actuals.insert(order.parameter(index), actual.clone());
        uses.record(scope, actual, Use::Forward(name.clone(), formal.clone()));
    }
    records.calls.insert(
        SourceSemanticAnchor::for_node(syntax),
        CheckedContextCall {
            order,
            names: actuals,
        },
    );
    Ok(())
}

impl CanonicalSourceFrontend {
    pub fn context_requirements(
        &mut self,
        document: &DocumentSyntax,
    ) -> Result<Vec<CanonicalContextRequirement>, SourceSemanticError> {
        self.checked_contexts = None;
        let mut records = ContextRecords::new(document);
        let mut signatures = BTreeMap::new();
        let mut declarations = Declarations::default();
        for function in document
            .root_scope_nodes()
            .filter(|n| n.kind() == SyntaxKind::FunctionDefine)
        {
            let name = source_function_name(&function)?;
            declarations.bind(&name, Role::Function, None, &function)?;
            signatures.insert(name, Signature::collect(&function)?);
        }
        let mut uses = Uses::default();
        let mut arguments = BTreeSet::new();
        let mut pending = vec![(document.syntax().clone(), "")];
        while let Some((node, mut scope)) = pending.pop() {
            if matches!(
                node.kind(),
                SyntaxKind::MikaSection | SyntaxKind::InlineMechCode | SyntaxKind::FsmSpecification
            ) {
                continue;
            }
            if let Some(fence) = CodeBlockSyntax::cast(node.clone()) {
                if fence.participates_in_root()
                    && let Some(code) = fence.mech_code()
                {
                    pending.push((code.syntax().clone(), scope));
                }
                continue;
            }
            if node.kind() == SyntaxKind::FunctionDefine {
                scope = signatures
                    .get_key_value(&source_function_name(&node)?)
                    .unwrap()
                    .0;
            }
            if let Some(send) = ContextSendSyntax::cast(node.clone()) {
                let target = required_child(send.target(), &node, "a send target")?;
                let Some(VariableStemSyntax::Context(path)) = target.stem() else {
                    return Err(callable_error(
                        &node,
                        "source-semantics/resource-target",
                        "expected an addressed send".into(),
                    ));
                };
                operation(
                    &path,
                    ResourceIntent::Send,
                    scope,
                    &signatures,
                    &mut uses,
                    &mut records,
                )?;
                let expression = required_child(send.expression(), &node, "a send value")?;
                pending.push((expression.syntax().clone(), scope));
                continue;
            }
            if let Some(assignment) = VariableAssignSyntax::cast(node.clone())
                && let Some(target) = assignment.target()
                && let Some(SliceStemSyntax::Context(path)) = target.stem()
            {
                operation(
                    &path,
                    ResourceIntent::Assign,
                    scope,
                    &signatures,
                    &mut uses,
                    &mut records,
                )?;
                let expression = required_child(assignment.value(), &node, "an assigned value")?;
                pending.push((expression.syntax().clone(), scope));
                if let Some(selectors) = target.subscripts() {
                    pending.push((selectors.syntax().clone(), scope));
                }
                continue;
            }
            if let Some(path) = PrefixedContextPathSyntax::cast(node.clone()) {
                operation(
                    &path,
                    ResourceIntent::Read,
                    scope,
                    &signatures,
                    &mut uses,
                    &mut records,
                )?;
                continue;
            }
            call_inputs(
                &node,
                scope,
                &signatures,
                &mut uses,
                &mut records,
                &mut arguments,
            )?;
            if node.kind() == SyntaxKind::ContextValue && !arguments.remove(&node.range().start) {
                return Err(context_value_error(&node));
            }
            let start = pending.len();
            pending.extend(node.children().map(|child| (child, scope)));
            pending[start..].reverse();
        }

        // A recursive forwarding cycle adds no new path once the same
        // formal is reached with the same actual. Never merge aliases here.
        let mut result = vec![];
        let mut visited = BTreeSet::new();
        for (context, root) in &uses.roots {
            let mut work = vec![root];
            while let Some(usage) = work.pop() {
                match usage {
                    Use::Operation(path, intent, operation) => {
                        result.push(CanonicalContextRequirement::Operation {
                            context: context.clone(),
                            path: path.clone(),
                            intent: *intent,
                            operation: operation.clone(),
                        })
                    }
                    Use::Forward(name, formal) => {
                        let key = (name.clone(), formal.clone());
                        if visited.insert((context, name, formal)) {
                            result.push(CanonicalContextRequirement::View {
                                context: context.clone(),
                                required: signatures[name].views[formal].clone(),
                            });
                            if let Some(body) = uses.parameters.get(&key) {
                                work.extend(body.iter().rev());
                            }
                        }
                    }
                }
            }
        }
        if !result.is_empty() || signatures.values().any(|s| !s.views.is_empty()) {
            self.checked_contexts = Some(Arc::new(records));
        }
        Ok(result)
    }
}
