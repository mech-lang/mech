//! Named function arguments are resolved before constructing the value graph.
use super::*;

#[derive(Clone)]
pub(in super::super::super) struct FunctionKind {
    pub(in super::super::super) parameters: Box<[SchemaDraft]>,
    pub(in super::super::super) result: SchemaDraft,
}

#[derive(Clone)]
pub(in super::super::super) struct SourceCallable {
    pub(in super::super::super) kind: FunctionKind,
    pub(super) function: LinkedSourceFunction,
    plan: Arc<DocumentFunctionPlan>,
}

/// A document call retains its lexical declaration across argument evaluation
/// and every expansion of a counted stage. Callback kinds describe the public
/// signature, which may be narrower than the implementation's input kinds.
pub(in super::super::super) struct ResolvedDocumentCall {
    name: String,
    function: Option<LinkedSourceFunction>,
    plan: Arc<DocumentFunctionPlan>,
    contract: Option<FunctionKind>,
    bindings: CheckedContextCall,
}

pub(in super::super::super) enum CallArgument<'a> {
    Expression(&'a ExpressionSyntax),
    Value(PendingValue),
}

impl ResolvedDocumentCall {
    pub(in super::super::super) fn callback(callback: SourceCallable) -> Self {
        Self {
            name: callback.function.name.clone(),
            function: Some(callback.function),
            plan: callback.plan,
            contract: Some(callback.kind),
            bindings: CheckedContextCall::default(),
        }
    }

    fn schema(&self, ordinal: usize) -> Option<&SchemaDraft> {
        if let Some(kind) = &self.contract {
            return kind.parameters.get(ordinal);
        }
        let parameter = self.plan.parameter_order.get(ordinal)?;
        self.plan
            .parameters
            .iter()
            .find(|(name, _)| name == parameter)
            .map(|(_, schema)| schema)
    }

    pub(in super::super::super) fn carrier_schema(
        &self,
        source: usize,
        syntax: &SyntaxNode,
    ) -> Result<&SchemaDraft, SourceSemanticError> {
        self.schema(self.bindings.order.parameter(source))
            .ok_or_else(|| {
                callable_error(
                    syntax,
                    "source-semantics/invalid-application-carrier",
                    "a carried value requires a data parameter".into(),
                )
            })
    }
}

pub(super) fn callable_error(
    syntax: &SyntaxNode,
    code: &'static str,
    message: String,
) -> SourceSemanticError {
    SourceSemanticError {
        code,
        message,
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

pub(in super::super::super) fn callable_kind_accepts(
    actual: &SchemaDraft,
    expected: &SchemaDraft,
) -> bool {
    actual == expected
        || (actual.dimension_parameters == expected.dimension_parameters
            && schema_annotation_accepts(&actual.body, &expected.body))
        || annotation_shape_identity::equivalent(actual, expected)
}

pub(super) fn statement_function_result(
    outputs: &[(String, SchemaDraft)],
    call: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    if let [(_, schema)] = outputs {
        return Ok(schema.clone());
    }
    let mut dimensions = Vec::new();
    let fields = outputs
        .iter()
        .map(|(_, schema)| {
            embed_schema_draft(
                schema,
                &mut dimensions,
                SourceSemanticAnchor::for_node(call),
            )
        })
        .collect::<Result<_, _>>()?;
    Ok(SchemaDraft {
        dimension_parameters: dimensions.into_boxed_slice(),
        body: SchemaBody::Tuple(fields),
    })
}

impl SemanticBuilder {
    pub(super) fn function_kind_annotation(
        &self,
        annotation: &KindAnnotationSyntax,
    ) -> Result<Option<FunctionKind>, SourceSemanticError> {
        let Some(optional) = annotation.kind() else {
            return Ok(None);
        };
        let Some(KindValueSyntax::Function(function)) =
            optional.kind().and_then(|kind| kind.value())
        else {
            return Ok(None);
        };
        if optional.question_mark().is_some() {
            return Err(function_kind_storage_error(annotation.syntax()));
        }
        let schema = |kind: &mech_syntax::document::KindWithOptionSyntax| {
            let mut dimensions = DimensionEnvironmentBuilder::new();
            let body =
                optional_schema_body(kind, &mut dimensions, &self.types.kinds, &BTreeSet::new())?;
            Ok(SchemaDraft {
                body,
                dimension_parameters: dimensions.into_declarations(),
            })
        };
        let parameters = function
            .parameter_kinds()
            .iter()
            .map(schema)
            .collect::<Result<_, SourceSemanticError>>()?;
        let result = self.required(
            function.result(),
            function.syntax(),
            "a function result kind",
        )?;
        Ok(Some(FunctionKind {
            parameters,
            result: schema(&result)?,
        }))
    }

    pub(in super::super::super) fn bound_source_callable(
        &self,
        name: &str,
    ) -> Option<&SourceCallable> {
        if self.bindings.contains_key(name) {
            return None;
        }
        self.callable_bindings.get(name)
    }

    /// A named callable is compile-time evidence. Keep its defining scope
    /// and checked signature instead of allocating a graph input for its name.
    pub(in super::super::super) fn bind_callable_alias(
        &mut self,
        definition: &VariableDefineSyntax,
    ) -> Result<bool, SourceSemanticError> {
        let (Some(variable), Some(expression)) = (definition.variable(), definition.value()) else {
            return Ok(false);
        };
        if definition.mutability_marker().is_some() || variable.annotation().is_some() {
            return Ok(false);
        }
        let Some(VariableStemSyntax::Identifier(target)) = variable.stem() else {
            return Ok(false);
        };
        let Some(callable) = self.try_source_callable(&expression)? else {
            return Ok(false);
        };
        let name = node_text(target.syntax())?;
        if !self.scope_definitions.insert(name.clone()) {
            return Err(callable_error(
                variable.syntax(),
                "source-semantics/variable-already-defined",
                format!("variable {name:?} is already defined in this scope"),
            ));
        }
        self.callable_bindings.insert(name, callable);
        Ok(true)
    }

    pub(in super::super::super) fn source_callable_expression(
        &mut self,
        expression: &ExpressionSyntax,
    ) -> Result<SourceCallable, SourceSemanticError> {
        self.try_source_callable(expression)?.ok_or_else(|| {
            callable_error(
                expression.syntax(),
                "source-semantics/expected-named-function",
                "a function argument requires a named Mech function".to_owned(),
            )
        })
    }

    fn try_source_callable(
        &mut self,
        expression: &ExpressionSyntax,
    ) -> Result<Option<SourceCallable>, SourceSemanticError> {
        let Some(variable) = standalone_pattern_variable(expression) else {
            return Ok(None);
        };
        let Some(VariableStemSyntax::Identifier(name)) = variable.stem() else {
            return Ok(None);
        };
        if variable.annotation().is_some() {
            return Ok(None);
        }
        let name = node_text(name.syntax())?;
        if let Some(function) = self.bound_source_callable(&name) {
            return Ok(Some(function.clone()));
        }
        if self.bindings.contains_key(&name) {
            return Ok(None);
        }
        let function = if let Some(function) = self.linked_source_functions.get(&name) {
            function.clone()
        } else if self.local_functions.contains_key(&name) {
            LinkedSourceFunction {
                name,
                scope: Arc::new(LinkedSourceScope::capture_callable(self)),
            }
        } else {
            return Ok(None);
        };
        let (kind, plan) = function.in_defining_scope(self, |builder, name| {
            let plan = builder.document_function_plan(name)?;
            if !plan.context_parameters.is_empty() {
                return Err(callable_error(
                    expression.syntax(),
                    "source-semantics/incompatible-function-kind",
                    format!("{name} requires explicit context arguments"),
                ));
            }
            if !plan.function_parameters.is_empty() {
                return Err(callable_error(
                    expression.syntax(),
                    "source-semantics/nested-function-kind",
                    format!("function {name} takes another function argument"),
                ));
            }
            let result = plan
                .body
                .as_ref()
                .ok_or_else(|| {
                    callable_error(
                        expression.syntax(),
                        "source-semantics/unsupported-function-body",
                        format!("function {name} has no callable body"),
                    )
                })?
                .result
                .clone();
            Ok((
                FunctionKind {
                    parameters: plan
                        .parameters
                        .iter()
                        .map(|(_, kind)| kind.clone())
                        .collect(),
                    result,
                },
                plan,
            ))
        })?;
        Ok(Some(SourceCallable {
            kind,
            function,
            plan,
        }))
    }

    pub(in super::super::super) fn resolve_document_call(
        &mut self,
        name: &str,
        names: &[String],
        syntax: &SyntaxNode,
    ) -> Result<ResolvedDocumentCall, SourceSemanticError> {
        if let Some(callback) = self.bound_source_callable(name) {
            if names.len() != callback.kind.parameters.len()
                || names.iter().any(|name| !name.is_empty())
            {
                return Err(callable_error(
                    syntax,
                    "source-semantics/incompatible-function-call",
                    format!(
                        "function kind requires {} positional arguments",
                        callback.kind.parameters.len()
                    ),
                ));
            }
            return Ok(ResolvedDocumentCall::callback(callback.clone()));
        }
        let function = self.linked_source_functions.get(name).cloned();
        let plan = if let Some(function) = &function {
            function
                .in_defining_scope(self, |builder, name| builder.document_function_plan(name))?
        } else if self.local_functions.contains_key(name) {
            self.document_function_plan(name)?
        } else {
            return Err(callable_error(
                syntax,
                "source-semantics/unknown-function",
                format!("unknown function {name}"),
            ));
        };
        let bindings = if plan.context_parameters.is_empty() {
            let order = crate::source_semantics::ArgumentOrder::resolve(
                name,
                plan.parameter_order.iter().map(|p| Some(p.as_str())),
                names,
            )
            .map_err(|(code, message)| callable_error(syntax, code, message))?;
            CheckedContextCall {
                order,
                ..Default::default()
            }
        } else {
            let checked = self
                .checked_contexts
                .as_ref()
                .and_then(|records| records.calls.get(&SourceSemanticAnchor::for_node(syntax)))
                .ok_or_else(|| {
                    callable_error(
                        syntax,
                        "source-semantics/context-argument",
                        format!("missing checked context arguments for {name}"),
                    )
                })?;
            checked.clone()
        };
        Ok(ResolvedDocumentCall {
            name: name.to_owned(),
            function,
            plan,
            contract: None,
            bindings,
        })
    }

    pub(in super::super::super) fn emit_document_call<'a>(
        &mut self,
        call: &ResolvedDocumentCall,
        arguments: impl IntoIterator<Item = CallArgument<'a>>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let name = &call.name;
        let plan = &call.plan;
        let mut callbacks = BTreeMap::new();
        let mut contexts = BTreeMap::new();
        let inputs = call.bindings.order.evaluate(arguments, |ordinal, argument| {
            let parameter = &plan.parameter_order[ordinal];
            if plan.context_parameters.contains(&ordinal) {
                let actual = call.bindings.names.get(&ordinal).ok_or_else(|| {
                    callable_error(
                        syntax,
                        "source-semantics/context-argument",
                        format!("missing context for {name} parameter @{parameter}"),
                    )
                })?;
                let bound = self.bound_context(actual, syntax)?;
                contexts.insert(parameter.clone(), bound.to_owned());
                Ok(None)
            } else if let Some(expected) = plan.function_parameters.get(&ordinal) {
                let CallArgument::Expression(argument) = argument else {
                    return Err(callable_error(
                        syntax,
                        "source-semantics/expected-named-function",
                        format!("parameter {parameter} requires a named Mech function"),
                    ));
                };
                let mut callback = self.source_callable_expression(argument)?;
                // Document callbacks admit only pure, observing signatures.
                let candidate = &callback.kind;
                if !mech_core::type_system::callback_accepts(
                    expected.parameters.iter().map(|p| (p, false)),
                    candidate.parameters.iter().map(|p| (p, false)),
                    &expected.result,
                    &candidate.result,
                    Some(0),
                    Some(0),
                    |receiver, source| callable_kind_accepts(source, receiver),
                ) {
                    return Err(callable_error(
                        argument.syntax(),
                        "source-semantics/incompatible-function-kind",
                        format!(
                            "function argument does not satisfy the kind declared for {parameter}"
                        ),
                    ));
                }
                callback.kind = expected.clone();
                callbacks.insert(parameter.clone(), callback);
                Ok(None)
            } else {
                let declared = call.schema(ordinal).expect("each value parameter has a schema");
                let value = match argument {
                    CallArgument::Expression(expression) => self.expression_with_expected(
                        expression, Some(ExpectedSchema::CallArgument(declared)),
                    )?.0,
                    CallArgument::Value(value) => value,
                };
                let value = if call.contract.is_some() {
                    self.conform_schema_draft(
                        value, declared, syntax, "source-semantics/incompatible-function-argument",
                        "argument does not satisfy the function kind",
                    )?
                } else { value };
                Ok(Some(value))
            }
        })?;
        let inputs = inputs.into_iter().flatten().collect();
        let emit = |builder: &mut Self, name: &str| {
            builder.emit_document_body(name, plan, inputs, callbacks, contexts, syntax)
        };
        let value = match &call.function {
            Some(function) => function.in_defining_scope(self, emit)?,
            None => emit(self, name)?,
        };
        if let Some(contract) = &call.contract {
            self.conform_schema_draft(
                value,
                &contract.result,
                syntax,
                "source-semantics/incompatible-function-output",
                "result does not satisfy the function kind",
            )
        } else {
            Ok(value)
        }
    }
}
