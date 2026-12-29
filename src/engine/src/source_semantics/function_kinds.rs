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
        let schema = |kind: &KindSyntax, optional: bool| {
            let mut dimensions = DimensionEnvironmentBuilder::new();
            let body =
                kind_schema_body(kind, &mut dimensions, &self.types.kinds, &BTreeSet::new())?;
            Ok(SchemaDraft {
                body: if optional {
                    SchemaBody::Option(Box::new(body))
                } else {
                    body
                },
                dimension_parameters: dimensions.into_declarations(),
            })
        };
        let parameters = function
            .parameters()
            .iter()
            .map(|kind| schema(kind, false))
            .collect::<Result<_, SourceSemanticError>>()?;
        let result = self.required(
            function.result(),
            function.syntax(),
            "a function result kind",
        )?;
        let inner = self.required(result.kind(), result.syntax(), "a function result kind")?;
        Ok(Some(FunctionKind {
            parameters,
            result: schema(&inner, result.question_mark().is_some())?,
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
        let kind = function.in_defining_scope(self, |builder, name| {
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
            Ok(FunctionKind {
                parameters: plan
                    .parameters
                    .iter()
                    .map(|(_, kind)| kind.clone())
                    .collect(),
                result,
            })
        })?;
        Ok(Some(SourceCallable { kind, function }))
    }

    pub(in super::super::super) fn invoke_callback(
        &mut self,
        callback: &SourceCallable,
        inputs: Vec<PendingValue>,
        names: &[String],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if inputs.len() != callback.kind.parameters.len()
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
        let inputs = inputs
            .into_iter()
            .zip(&callback.kind.parameters)
            .map(|(value, kind)| {
                self.conform_schema_draft(
                    value,
                    kind,
                    syntax,
                    "source-semantics/incompatible-function-argument",
                    "argument does not satisfy the function kind",
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let value = callback.function.in_defining_scope(self, |builder, name| {
            builder.inline_document_function(name, inputs, names, syntax)
        })?;
        self.conform_schema_draft(
            value,
            &callback.kind.result,
            syntax,
            "source-semantics/incompatible-function-output",
            "result does not satisfy the function kind",
        )
    }

    // The value-argument context depends on the formal declaration.
    // An unrelated callback parameter must never change literal typing.
    pub(in super::super::super) fn document_call_plan(
        &mut self,
        name: &str,
    ) -> Result<Option<Arc<DocumentFunctionPlan>>, SourceSemanticError> {
        if self.bound_source_callable(name).is_some() {
            return Ok(None);
        }
        let plan = if let Some(function) = self.linked_source_functions.get(name).cloned() {
            function
                .in_defining_scope(self, |builder, name| builder.document_function_plan(name))?
        } else if self.local_functions.contains_key(name) {
            self.document_function_plan(name)?
        } else {
            return Ok(None);
        };
        Ok(Some(plan))
    }

    pub(in super::super::super) fn invoke_document_call(
        &mut self,
        name: &str,
        plan: &DocumentFunctionPlan,
        receiver: Option<PendingValue>,
        values: &[ExpressionSyntax],
        names: &[String],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (order, mut actuals) = if plan.context_parameters.is_empty() {
            let order = crate::source_semantics::ArgumentOrder::resolve(
                name,
                plan.parameter_order.iter().map(|p| Some(p.as_str())),
                names,
            )
            .map_err(|(code, message)| callable_error(syntax, code, message))?;
            (order, BTreeMap::new())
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
            (checked.order.clone(), checked.names.clone())
        };
        let mut inputs = Vec::with_capacity(names.len());
        let mut callbacks = BTreeMap::new();
        let mut contexts = BTreeMap::new();
        let receiver_count = usize::from(receiver.is_some());
        for i in 0..names.len() {
            let ordinal = order.parameter(i);
            let parameter = &plan.parameter_order[ordinal];
            let argument = i.checked_sub(receiver_count).map(|i| &values[i]);
            if plan.context_parameters.contains(&ordinal) {
                let actual = actuals.remove(&ordinal).ok_or_else(|| {
                    callable_error(
                        syntax,
                        "source-semantics/context-argument",
                        format!("missing context for {name} parameter @{parameter}"),
                    )
                })?;
                let bound = self.bound_context(&actual, syntax)?;
                contexts.insert(parameter.clone(), bound.to_owned());
                inputs.push(None);
            } else if let Some(expected) = plan.function_parameters.get(&ordinal) {
                let argument = argument.ok_or_else(|| {
                    callable_error(
                        syntax,
                        "source-semantics/expected-named-function",
                        format!("parameter {parameter} requires a named Mech function"),
                    )
                })?;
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
                inputs.push(None);
            } else {
                let value = if let Some(argument) = argument {
                    let (_, declared) = plan
                        .parameters
                        .iter()
                        .find(|(name, _)| name == parameter)
                        .expect("each value parameter has a schema");
                    self.expression_with_expected(
                        argument,
                        Some(ExpectedSchema::CallArgument(declared)),
                    )?
                    .0
                } else {
                    receiver.expect("the initial receiver supplies this argument")
                };
                inputs.push(Some(value));
            }
        }
        let inputs = order.bind(inputs).into_iter().flatten().collect();
        self.inline_document_function_with_callbacks(name, inputs, callbacks, contexts, syntax)
    }
}
