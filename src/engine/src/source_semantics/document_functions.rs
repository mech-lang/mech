//! Local function calls expand into the same canonical operation graph as their caller.

use super::comprehension::{Qualifier, canonical_component_schema_draft};
use super::*;
use mech_syntax::document::{
    ApplicationExpressionSyntax, ComprehensionQualifierSyntax, ComprehensionQualifierValueSyntax,
    FunctionCallSyntax, MatchArmSyntax, MatrixComprehensionSyntax, SetComprehensionSyntax,
};

#[path = "context_inputs.rs"]
pub(in super::super) mod context_inputs;

#[path = "recursive_statement_functions.rs"]
mod recursive_statements;
fn callable_error(syntax: &SyntaxNode, code: &'static str, message: String) -> SourceSemanticError {
    SourceSemanticError {
        code,
        message,
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

/// Context authority and callback identity are invariant for the lifetime
/// of one lexical frame. Keep original formal positions even when the
/// resident carrier includes only data and sampled observations.
#[derive(Default)]
pub(in crate::source_semantics) struct RecursiveBindings {
    contexts: Vec<(usize, String, String)>,
    callbacks: Vec<(usize, crate::draft16::SelectedFunction)>,
}

impl RecursiveBindings {
    pub(in crate::source_semantics) fn context(
        &mut self,
        position: usize,
        name: &str,
        provider: &str,
    ) {
        self.contexts.push((position, name.into(), provider.into()));
    }

    pub(in crate::source_semantics) fn callback(
        &mut self,
        position: usize,
        origin: &str,
        signature: &crate::draft16::Signature,
    ) {
        self.callbacks.push((
            position,
            crate::draft16::SelectedFunction {
                binding: None,
                origin: origin.into(),
                signature: signature.clone(),
            },
        ));
    }

    fn require_same(
        &self,
        name: &str,
        next: &Self,
        call: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if self.contexts != next.contexts {
            return Err(callable_error(
                call,
                "source-semantics/recursive-context-change",
                format!("recursive calls to {name} must retain their context bindings"),
            ));
        }
        if self.callbacks != next.callbacks {
            return Err(callable_error(
                call,
                "source-semantics/recursive-callback-change",
                format!("recursive calls to {name} must keep the same function arguments"),
            ));
        }
        Ok(())
    }
}

/// A recursive call uses the active lexical frame's carrier. Its dimensions
/// can be turn-scoped even when the seed and the next argument are constants.
pub(in crate::source_semantics) struct CallFrame {
    name: String,
    bindings: Option<RecursiveBindings>,
    output: SchemaDraft,
    packed: Option<SchemaDraft>,
    depth: usize,
    comprehension_depth: usize,
}

impl SemanticBuilder {
    fn enter_call_frame(
        &mut self,
        name: &str,
        output: SchemaDraft,
        subject: PendingValue,
        packed: bool,
        bindings: Option<RecursiveBindings>,
    ) -> Result<(), SourceSemanticError> {
        let packed = if packed {
            Some(self.schema_draft_of(subject)?.into_owned())
        } else {
            None
        };
        self.active_recursive_outputs.push(CallFrame {
            name: name.to_owned(),
            bindings,
            output,
            packed,
            depth: self.control_depth + 1,
            comprehension_depth: self.comprehension_depth,
        });
        Ok(())
    }

    pub(in crate::source_semantics) fn in_call_frame(&self, name: &str) -> bool {
        self.active_recursive_outputs
            .iter()
            .any(|target| target.name == name)
    }

    pub(in crate::source_semantics) fn emit_recursive_call(
        &mut self,
        name: &str,
        bindings: RecursiveBindings,
        arguments: Vec<PendingValue>,
        call: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let error = |reason| {
            callable_error(
                call,
                "source-semantics/recursive-function",
                format!("function {name} {reason}"),
            )
        };
        let frame = self
            .active_recursive_outputs
            .iter()
            .rev()
            .find(|frame| frame.name == name)
            .ok_or_else(|| error("has no active callable frame"))?;
        frame
            .bindings
            .as_ref()
            .ok_or_else(|| error("has no recursive argument frame"))?
            .require_same(name, &bindings, call)?;
        if self.comprehension_depth != frame.comprehension_depth {
            return Err(recursive_comprehension(name, call));
        }
        let ancestor = self
            .control_depth
            .checked_sub(frame.depth)
            .and_then(|depth| u8::try_from(depth).ok())
            .ok_or_else(|| error("has no enclosing lexical match"))?;
        let schema = frame.output.clone();
        let argument = match frame.packed.clone() {
            Some(carrier) => {
                let mut arguments = arguments;
                if let SchemaBody::Tuple(fields) = &carrier.body {
                    for (edge, field) in arguments.iter_mut().zip(fields) {
                        if let Some(target) = selected_matrix_result::row_opening(
                            &self.schema_draft(*edge)?.body, &carrier, field,
                        ) {
                            *edge = self.emit_with_schema_draft(
                                "convert/kind", vec![*edge], target, call,
                                "implicit-conversion", None,
                            );
                        }
                    }
                }
                self.emit_with_schema_draft(
                    "core/composite-pack", arguments, carrier, call,
                    "function-arguments", Some(name.to_owned()),
                )
            }
            None => match arguments.as_slice() {
                [argument] => *argument,
                _ => return Err(error("has an incompatible recursive argument list")),
            },
        };
        let index = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::RecursiveCall(ancestor),
            inferable_projection: false,
            inputs: vec![argument],
            schema: schema.into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: format!("function/{name}/recur"),
                role: "recursive-call",
                detail: Some(name.to_owned()),
                anchor: SourceSemanticAnchor::for_node(call),
            },
        });
        Ok(PendingValue::Node(index))
    }
}

enum PatternLiftOutput {
    Set { upper_bound: Option<DimensionExpr> },
    Matrix { source_schema: SchemaDraft },
}

impl PatternLiftOutput {
    /// The producer owns both matrix axes. A set can shrink after
    /// conversion or evaluation, so its input count is only an upper bound.
    fn collection(
        source: &SchemaDraft,
        sets: bool,
        accepts: impl FnOnce(&SchemaBody) -> bool,
    ) -> Option<(SchemaBody, Self)> {
        let element = match &source.body {
            SchemaBody::Matrix { element, .. } => element,
            SchemaBody::Set { element, .. } if sets => element,
            _ => return None,
        };
        if !accepts(element) {
            return None;
        }
        let output = match &source.body {
            SchemaBody::Set { cardinality, .. } => {
                let upper_bound = match cardinality {
                    CardinalitySpec::Exact(value) => Some(value.clone()),
                    CardinalitySpec::Dynamic { upper_bound } => upper_bound.clone(),
                }
                .filter(|value| {
                    source.dimension_parameters.is_empty()
                        || matches!(value, DimensionExpr::Constant(_))
                });
                Self::Set { upper_bound }
            }
            _ => Self::Matrix {
                source_schema: source.clone(),
            },
        };
        Some((element.as_ref().clone(), output))
    }
}

struct PatternLift {
    id: crate::ControlBlockId,
    binding: u32,
    source: PendingValue,
    output: PatternLiftOutput,
}

fn call_names(node: &SyntaxNode) -> Result<Vec<String>, SourceSemanticError> {
    let mut callees = Vec::new();
    if let Some(call) = FunctionCallSyntax::cast(node.clone())
        && let Some(function) = call.function()
    {
        callees.push(node_text(function.syntax())?);
    }
    if let Some(application) = ApplicationExpressionSyntax::cast(node.clone()) {
        for stage in application.stages() {
            if let Some(function) = stage.function() {
                callees.push(node_text(function.syntax())?);
            }
        }
    }
    Ok(callees)
}

/// Only calls to declarations in this lexical environment can close a
/// cycle. Calls through parameters are checked against the parameter's
/// contract, even when its name also denotes a module function.
#[derive(Default)]
pub(crate) struct FunctionCallSites {
    pub targets: BTreeSet<String>,
    // Keep the first occurrence for a diagnostic if this edge closes a
    // recursive cycle. Entering a recursive function from outside is fine.
    comprehensions: BTreeMap<String, SyntaxNode>,
}

pub(crate) fn function_call_sites<'a>(
    node: &SyntaxNode,
    machine: impl Fn(&str) -> Option<&'a super::document_fsms::DeclaredFsm>,
) -> Result<FunctionCallSites, SourceSemanticError> {
    fn collect<'a>(
        node: &SyntaxNode,
        calls: &mut FunctionCallSites,
        nested: bool,
        machine: &impl Fn(&str) -> Option<&'a super::document_fsms::DeclaredFsm>,
    ) -> Result<(), SourceSemanticError> {
        let nested = nested
            || SetComprehensionSyntax::cast(node.clone()).is_some()
            || MatrixComprehensionSyntax::cast(node.clone()).is_some();
        for name in call_names(node)? {
            if nested {
                calls
                    .comprehensions
                    .entry(name.clone())
                    .or_insert_with(|| node.clone());
            }
            calls.targets.insert(name);
        }
        // Suspension is a declaration error even if this function has no
        // callers or its generic body is never specialized.
        if let Some(call) = FsmPipeSyntax::cast(node.clone())
            && let Some(name) = call.instance().and_then(|instance| instance.name())
            && let Some(decl) = machine(&node_text(name.syntax())?)
        {
            decl.require_function_call(node)?;
        }
        for child in node.children() {
            collect(&child, calls, nested, machine)?;
        }
        Ok(())
    }
    let mut calls = FunctionCallSites::default();
    collect(node, &mut calls, false, &machine)?;
    for input in node
        .children()
        .filter(|n| n.kind() == SyntaxKind::FunctionArg)
    {
        if let Some(id) = input
            .children()
            .find(|n| n.kind() == SyntaxKind::Identifier)
        {
            let name = node_text(&id)?;
            calls.targets.remove(&name);
            calls.comprehensions.remove(&name);
        }
    }
    Ok(calls)
}

pub(crate) fn recursive<'a>(
    root: &'a str,
    edges: impl Fn(&str) -> Option<&'a BTreeSet<String>>,
) -> bool {
    calls_back_to(root, root, edges)
}

fn recursive_comprehension(name: &str, call: &SyntaxNode) -> SourceSemanticError {
    callable_error(
        call,
        "source-semantics/recursive-comprehension",
        format!("recursive function {name} cannot cross a comprehension invocation"),
    )
}

impl FunctionCallSites {
    pub(crate) fn check_recursive_edges<'a>(
        &self,
        root: &'a str,
        edges: impl Fn(&str) -> Option<&'a BTreeSet<String>>,
    ) -> Result<(), SourceSemanticError> {
        for (target, call) in &self.comprehensions {
            if calls_back_to(root, target, &edges) {
                return Err(recursive_comprehension(root, call));
            }
        }
        Ok(())
    }
}

fn calls_back_to<'a>(
    root: &str,
    start: &str,
    edges: impl Fn(&str) -> Option<&'a BTreeSet<String>>,
) -> bool {
    let mut visited = BTreeSet::new();
    let mut stack = vec![start];
    while let Some(name) = stack.pop() {
        if let Some(calls) = edges(name) {
            if calls.contains(root) {
                return true;
            }
            stack.extend(
                calls
                    .iter()
                    .filter(|k| visited.insert(k.as_str()))
                    .map(String::as_str),
            );
        }
    }
    false
}

/// A recursive pattern call rebinds its argument from this visit's
/// payload. Only a free use can read the earlier invocation's subject.
pub(crate) fn recursive_arm_capture<'a>(
    pattern: Option<&PatternSyntax>,
    guard: Option<&SyntaxNode>,
    value: &SyntaxNode,
    parameters: impl IntoIterator<Item = &'a str>,
) -> Result<Option<String>, SourceSemanticError> {
    let mut bindings = Vec::new();
    if let Some(pattern) = pattern {
        collect_pattern_bindings(pattern, &mut bindings)?;
    }
    for name in parameters {
        if bindings.iter().any(|binding| binding.name == name) {
            continue;
        }
        for node in guard.into_iter().chain([value]) {
            if references_variable(node, name)? {
                return Ok(Some(name.to_owned()));
            }
        }
    }
    Ok(None)
}

impl SourceSemanticError {
    pub(in crate::source_semantics) fn recursive_capture(
        name: &str,
        parameter: &str,
        node: &SyntaxNode,
    ) -> Self {
        Self {
            code: "source-semantics/recursive-function-capture",
            message: format!(
                "recursive function {name} must bind parameter {parameter} in every arm that reads it"
            ),
            anchor: SourceSemanticAnchor::for_node(node),
        }
    }
}

fn references_variable(node: &SyntaxNode, name: &str) -> Result<bool, SourceSemanticError> {
    references_free_variable(node, name, false)
}

fn references_pattern_variable(
    pattern: &PatternSyntax,
    name: &str,
    shadowed: bool,
) -> Result<bool, SourceSemanticError> {
    let value = pattern
        .value()
        .ok_or_else(|| missing_kind_child(pattern.syntax(), "pattern body"))?;
    let children = match value {
        PatternValueSyntax::Expression(expression) => {
            let item = singleton_set_item(&expression);
            return if standalone_pattern_variable(item.as_ref().unwrap_or(&expression)).is_some() {
                Ok(false)
            } else {
                references_free_variable(expression.syntax(), name, shadowed)
            };
        }
        PatternValueSyntax::Array(array) => array
            .elements()
            .iter()
            .filter_map(|element| element.pattern())
            .collect::<Vec<_>>(),
        PatternValueSyntax::Tuple(tuple) => tuple.items(),
        PatternValueSyntax::AtomStruct(tuple) => tuple.items(),
        PatternValueSyntax::TupleStruct(tuple) => tuple.items(),
        PatternValueSyntax::Wildcard(_) => Vec::new(),
    };
    for child in children {
        if references_pattern_variable(&child, name, shadowed)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn references_comprehension_variable(
    value: Option<ExpressionSyntax>,
    qualifiers: Vec<ComprehensionQualifierSyntax>,
    name: &str,
    mut shadowed: bool,
) -> Result<bool, SourceSemanticError> {
    for qualifier in qualifiers {
        match qualifier.value() {
            Some(ComprehensionQualifierValueSyntax::Generator(generator)) => {
                if let Some(source) = generator.source()
                    && references_free_variable(source.syntax(), name, shadowed)?
                {
                    return Ok(true);
                }
                if let Some(pattern) = generator.pattern() {
                    if references_pattern_variable(&pattern, name, shadowed)? {
                        return Ok(true);
                    }
                    let mut bindings = Vec::new();
                    collect_pattern_bindings(&pattern, &mut bindings)?;
                    shadowed |= bindings.iter().any(|binding| binding.name == name);
                }
            }
            Some(ComprehensionQualifierValueSyntax::Definition(definition)) => {
                let variable = definition.variable();
                for child in definition.syntax().children() {
                    if variable.as_ref().is_some_and(|variable| {
                        child.kind() == SyntaxKind::Variable
                            && child.range() == variable.syntax().range()
                    }) {
                        continue;
                    }
                    if references_free_variable(&child, name, shadowed)? {
                        return Ok(true);
                    }
                }
                if let Some(variable) = variable
                    && let Some(VariableStemSyntax::Identifier(identifier)) = variable.stem()
                {
                    shadowed |= node_text(identifier.syntax())? == name;
                }
            }
            Some(ComprehensionQualifierValueSyntax::Filter(filter)) => {
                if references_free_variable(filter.syntax(), name, shadowed)? {
                    return Ok(true);
                }
            }
            None => {}
        }
    }
    match value {
        Some(value) => references_free_variable(value.syntax(), name, shadowed),
        None => Ok(false),
    }
}

fn references_free_variable(
    node: &SyntaxNode,
    name: &str,
    shadowed: bool,
) -> Result<bool, SourceSemanticError> {
    if let Some(arm) = MatchArmSyntax::cast(node.clone()) {
        let mut arm_shadowed = shadowed;
        if let Some(pattern) = arm.pattern() {
            if references_pattern_variable(&pattern, name, shadowed)? {
                return Ok(true);
            }
            let mut bindings = Vec::new();
            collect_pattern_bindings(&pattern, &mut bindings)?;
            arm_shadowed |= bindings.iter().any(|binding| binding.name == name);
        }
        for expression in [arm.guard(), arm.value()].into_iter().flatten() {
            if references_free_variable(expression.syntax(), name, arm_shadowed)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if let Some(comprehension) = SetComprehensionSyntax::cast(node.clone()) {
        return references_comprehension_variable(
            comprehension.value(),
            comprehension.qualifiers(),
            name,
            shadowed,
        );
    }
    if let Some(comprehension) = MatrixComprehensionSyntax::cast(node.clone()) {
        return references_comprehension_variable(
            comprehension.value(),
            comprehension.qualifiers(),
            name,
            shadowed,
        );
    }
    // A slice owns its identifier directly, without a Variable child.
    // A free stem needs the current recursive argument just like a bare
    // read. Keep walking the selectors when a different stem is used.
    if !shadowed
        && let Some(slice) = SliceSyntax::cast(node.clone())
        && let Some(SliceStemSyntax::Identifier(stem)) = slice.stem()
        && node_text(stem.syntax())? == name
    {
        return Ok(true);
    }
    if let Some(variable) = VariableSyntax::cast(node.clone())
        && let Some(VariableStemSyntax::Identifier(identifier)) = variable.stem()
    {
        return Ok(!shadowed && node_text(identifier.syntax())? == name);
    }
    for child in node.children() {
        if references_free_variable(&child, name, shadowed)? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn context_parameter(node: &SyntaxNode) -> bool {
    use mech_syntax::document::SyntaxElement;
    node.children_with_tokens()
        .iter()
        .any(|e| matches!(e, SyntaxElement::Token(t) if t.kind() == SyntaxKind::At))
}

fn context_argument(
    parameter: &str,
    expression: Option<&ExpressionSyntax>,
    call: &SyntaxNode,
) -> Result<String, SourceSemanticError> {
    let context = expression
        .and_then(standalone_pattern_variable)
        .filter(|v| v.annotation().is_none())
        .and_then(|v| v.context_value())
        .ok_or_else(|| {
            callable_error(
                expression.map_or(call, AstNode::syntax),
                "source-semantics/context-argument",
                format!("parameter @{parameter} requires an explicit context"),
            )
        })?;
    Ok(node_text(context.syntax())?
        .trim_start_matches('@')
        .to_owned())
}

fn parameter_annotation(
    node: &SyntaxNode,
) -> Result<(String, KindAnnotationSyntax), SourceSemanticError> {
    let name = node
        .children()
        .find(|child| child.kind() == SyntaxKind::Identifier)
        .ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(node),
                "function parameter has no name".to_owned(),
            )
        })?;
    let annotation = node
        .children()
        .find_map(KindAnnotationSyntax::cast)
        .ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(node),
                "function parameter has no kind".to_owned(),
            )
        })?;
    Ok((node_text(&name)?, annotation))
}

pub(super) fn source_function_name(function: &SyntaxNode) -> Result<String, SourceSemanticError> {
    let name = function.children().find(|child| child.kind() == SyntaxKind::Identifier)
        .ok_or_else(|| internal(SourceSemanticAnchor::for_node(function), "function has no name".to_owned()))?;
    node_text(&name)
}

/// One declaration order for lexical checks and graph expansion.
struct Formal {
    name: String,
    annotation: KindAnnotationSyntax,
    context: bool,
}

fn formal_inputs(function: &SyntaxNode) -> Result<Vec<Formal>, SourceSemanticError> {
    let mut parameters = BTreeSet::new();
    function
        .children()
        .filter(|n| n.kind() == SyntaxKind::FunctionArg)
        .map(|arg| {
            let (name, annotation) = parameter_annotation(&arg)?;
            if !parameters.insert(name.clone()) {
                return Err(callable_error(
                    &arg,
                    "source-semantics/duplicate-function-parameter",
                    format!("duplicate parameter '{name}'"),
                ));
            }
            Ok(Formal {
                name,
                annotation,
                context: context_parameter(&arg),
            })
        })
        .collect()
}

fn checked_formals(function: &SyntaxNode) -> Result<Vec<Formal>, SourceSemanticError> {
    use mech_syntax::document::PrefixedContextPathSyntax;
    let formals = formal_inputs(function)?;
    let inputs: BTreeSet<_> = formals
        .iter()
        .filter(|p| p.context)
        .map(|p| &p.name)
        .collect();
    let mut nodes = vec![function.clone()];
    while let Some(node) = nodes.pop() {
        let context = if let Some(path) = PrefixedContextPathSyntax::cast(node.clone()) {
            path.context()
                .map(|id| node_text(id.syntax()))
                .transpose()?
        } else if node.kind() == SyntaxKind::ContextValue {
            Some(node_text(&node)?.trim_start_matches('@').to_owned())
        } else {
            None
        };
        if let Some(name) = context
            && !inputs.contains(&name)
        {
            return Err(SourceSemanticError {
                code: "source-semantics/implicit-context-capture",
                message: format!(
                    "function {} cannot capture @{name}. Pass the context explicitly",
                    source_function_name(function)?
                ),
                anchor: SourceSemanticAnchor::for_node(&node),
            });
        }
        nodes.extend(node.children());
    }
    Ok(formals)
}

impl CanonicalSourceFrontend {
    /// Check references even for functions that never run.
    pub fn validate_context_inputs(function: &SyntaxNode) -> Result<(), SourceSemanticError> {
        checked_formals(function).map(drop)
    }
}

impl SemanticBuilder {
    /// Emit the selected generator with a local binding for each element.
    pub(in crate::source_semantics) fn lift_collection(
        &mut self,
        source: PendingValue,
        name: &str,
        syntax: &SyntaxNode,
        lower: impl FnOnce(&mut Self, PendingValue) -> Result<PendingValue, SourceSemanticError>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let source_schema = self.schema_draft_of(source)?;
        let (element, output) =
            PatternLiftOutput::collection(source_schema.as_ref(), true, |_| true).ok_or_else(
                || {
                    internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "expected a matrix or set generator".to_owned(),
                    )
                },
            )?;
        let element = canonical_component_schema_draft(&source_schema, &element, syntax)?;
        let (lift, item) = self.begin_pattern_lift(source, &element, output, syntax)?;
        self.comprehension_depth += 1;
        let result = lower(self, item);
        self.comprehension_depth -= 1;
        self.control_depth -= 1;
        result.and_then(|result| self.finish_pattern_lift(lift, result, name, syntax))
    }

    fn begin_pattern_lift(
        &mut self,
        source: PendingValue,
        element: &SchemaDraft,
        output: PatternLiftOutput,
        call: &SyntaxNode,
    ) -> Result<(PatternLift, PendingValue), SourceSemanticError> {
        if !element.dimension_parameters.is_empty() {
            return Err(SourceSemanticError {
                code: "source-semantics/incompatible-function-argument",
                message: "collection-lifted function input requires a closed element kind"
                    .to_owned(),
                anchor: SourceSemanticAnchor::for_node(call),
            });
        }
        let id = self.collection_block_id(call)?;
        let binding =
            self.collection_binding(element.clone(), false, "collection-binding", call)?;
        self.control_depth += 1;
        Ok((
            PatternLift {
                id,
                binding,
                source,
                output,
            },
            PendingValue::Node(binding),
        ))
    }

    fn finish_pattern_lift(
        &mut self,
        lift: PatternLift,
        result: PendingValue,
        name: &str,
        call: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let output_element = self.schema_draft_of(result)?;
        let output_element = if output_element.dimension_parameters.is_empty() {
            output_element.into_owned()
        } else {
            // A projection can retain the source's dimension declarations.
            // Only free dimensions in the yielded element constrain its shape.
            canonical_component_schema_draft(&output_element, &output_element.body, call)?
        };
        if !output_element.dimension_parameters.is_empty() {
            return Err(SourceSemanticError {
                code: "source-semantics/incompatible-function-output",
                message: "collection-lifted function output requires a closed element kind"
                    .to_owned(),
                anchor: SourceSemanticAnchor::for_node(call),
            });
        }
        if matches!(lift.output, PatternLiftOutput::Set { .. }) {
            require_keyable_set_element(&output_element.body, &[], call)?;
            if !matches!(
                &output_element.body,
                SchemaBody::Bool
                    | SchemaBody::Index
                    | SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
            ) {
                return Err(SourceSemanticError {
                    code: "source-semantics/unsupported-lifted-set-result-kind",
                    message: "lifted set results require Bool, Index, or f64 elements".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(call),
                });
            }
        }

        let (kind, operation, schema) = match lift.output {
            PatternLiftOutput::Set { upper_bound } => (
                crate::ComprehensionKind::Set,
                "set/comprehension",
                SchemaDraft {
                    dimension_parameters: Box::new([]),
                    body: SchemaBody::Set {
                        element: Box::new(output_element.body.clone()),
                        cardinality: CardinalitySpec::Dynamic { upper_bound },
                    },
                },
            ),
            PatternLiftOutput::Matrix { source_schema } => {
                let SchemaBody::Matrix { dimensions, .. } = source_schema.body else {
                    unreachable!("matrix lifting retains its source schema")
                };
                (
                    crate::ComprehensionKind::MatrixPreserveShape,
                    "matrix/comprehension",
                    SchemaDraft {
                        dimension_parameters: source_schema.dimension_parameters,
                        body: SchemaBody::Matrix {
                            element: Box::new(output_element.body.clone()),
                            dimensions,
                        },
                    },
                )
            }
        };
        // The binding precedes every operation in the lifted body. Let the
        // common collection scheduler resolve captures and assign local IDs.
        let start = lift.binding as usize;
        let generator = Qualifier::Generator {
            source: lift.source,
            pattern: crate::CollectionPattern::Bind {
                local: 0,
                schema: PendingValue::Node(lift.binding),
            },
        };
        self.finish_collection(
            call,
            SourceSemanticNode {
                operation: operation.to_owned(),
                role: "function-lift",
                detail: Some(name.to_owned()),
                anchor: SourceSemanticAnchor::for_node(call),
            },
            lift.id,
            start,
            vec![(start + 1, generator)],
            kind,
            schema.into(),
            result,
            None,
        )
    }

    /// A partial function can fail when its caller selects an uncovered
    /// value. An enum function must still cover the declared variants.
    pub(in crate::source_semantics) fn partial_function_match(
        &self,
        scrutinee: PendingValue,
    ) -> Result<bool, SourceSemanticError> {
        Ok(!matches!(
            self.schema_draft_of(scrutinee)?.body,
            SchemaBody::Enum { .. }
        ))
    }

    /// The match itself owns the call target when its subject carries
    /// the complete argument frame. Pop even if an arm fails to lower.
    pub(in crate::source_semantics) fn with_pattern_frame(
        &mut self,
        name: &str,
        output: SchemaDraft,
        subject: PendingValue,
        packed: bool,
        bindings: Option<RecursiveBindings>,
        emit: impl FnOnce(&mut Self, bool) -> Result<PendingValue, SourceSemanticError>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let partial = self.partial_function_match(subject)?;
        self.enter_call_frame(name, output, subject, packed, bindings)?;
        let result = emit(self, partial);
        self.active_recursive_outputs.pop();
        result
    }
}

#[cfg(test)]
mod recursive_capture_tests {
    use super::*;

    use mech_syntax::document::{DocumentId, ParseConfig, Revision, TextSnapshot};

    fn expression(source: &str) -> ExpressionSyntax {
        fn find(node: SyntaxNode) -> Option<ExpressionSyntax> {
            ExpressionSyntax::cast(node.clone()).or_else(|| node.children().find_map(find))
        }
        let parsed = mech_syntax::document::parse_canonical_document(
            TextSnapshot::new(DocumentId(0x557), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.is_strictly_clean(), "{source}");
        let syntax = find(parsed.syntax()).unwrap();
        assert_eq!(syntax.syntax().range(), parsed.source.full_range());
        syntax
    }

    #[test]
    fn recursive_contexts_keep_their_formal_position_and_authority() {
        let call = expression("walk(1)");
        let bindings = |position, name: &str, provider: &str| {
            let mut bindings = RecursiveBindings::default();
            bindings.context(position, name, provider);
            bindings
        };
        let active = bindings(1, "first", "cli/input");
        active
            .require_same("walk", &bindings(1, "first", "cli/input"), call.syntax())
            .unwrap();
        for changed in [
            bindings(2, "first", "cli/input"),
            bindings(1, "second", "cli/input"),
            bindings(1, "first", "cli/other"),
        ] {
            let error = active
                .require_same("walk", &changed, call.syntax())
                .unwrap_err();
            assert_eq!(error.code, "source-semantics/recursive-context-change");
        }
    }

    #[test]
    fn nested_binders_only_shadow_their_own_scopes() {
        for (source, captures_n) in [
            ("(1 ? | n => n)", false),
            ("(n ? | x => x)", true),
            ("[n | n <- [1]]", false),
            ("[n | x <- [1]]", true),
            ("[x | x <- n]", true),
            ("n[1]", true),
            ("n.1", true),
            ("x[n]", true),
            ("x.n", false),
            ("(1 ? | n => n[1])", false),
            ("[n[1] | n <- [1]]", false),
        ] {
            assert_eq!(
                references_variable(expression(source).syntax(), "n").unwrap(),
                captures_n,
                "{source}"
            );
        }
    }
}
