//! Local function calls expand into the same canonical operation graph as their caller.

use super::comprehension::{Qualifier, canonical_component_schema_draft};
use super::*;
use mech_syntax::document::{
    ApplicationExpressionSyntax, ComprehensionQualifierSyntax, ComprehensionQualifierValueSyntax,
    FunctionCallSyntax, MatchArmSyntax, MatrixComprehensionSyntax, SetComprehensionSyntax,
};

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[path = "context_inputs.rs"]
pub(in super::super) mod context_inputs;

#[path = "recursive_statement_functions.rs"]
mod recursive_statements;
#[path = "function_kinds.rs"]
mod function_kinds;
pub(in super::super) use function_kinds::{CallArgument, ResolvedDocumentCall, SourceCallable};
pub(in super::super) use function_kinds::callable_kind_accepts;
use function_kinds::{FunctionKind, callable_error, statement_function_result};

/// Context authority and callback identity are invariant for the lifetime
/// of one lexical frame. Keep original formal positions even when the
/// resident carrier includes only data and sampled observations.
#[derive(Default)]
pub(in crate::source_semantics) struct RecursiveBindings {
    contexts: Vec<(usize, String, Option<String>)>,
    callbacks: Vec<(usize, CallbackDefinition)>,
}

enum CallbackDefinition {
    Document(LinkedSourceFunction),
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    Checked(Box<crate::draft16::SelectedFunction>),
}

impl PartialEq for CallbackDefinition {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Document(a), Self::Document(b)) => a.has_same_definition(b),
            #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
            (Self::Checked(a), Self::Checked(b)) => a == b,
            #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
            _ => false,
        }
    }
}

impl RecursiveBindings {
    fn document(
        parameters: &[String],
        callbacks: &BTreeMap<String, SourceCallable>,
        contexts: &BTreeMap<String, String>,
    ) -> Self {
        let mut bindings = Self::default();
        for (position, formal) in parameters.iter().enumerate() {
            if let Some(context) = contexts.get(formal) {
                bindings.contexts.push((position, context.clone(), None));
            }
            if let Some(callback) = callbacks.get(formal) {
                bindings.callbacks.push((
                    position,
                    CallbackDefinition::Document(callback.function.clone()),
                ));
            }
        }
        bindings
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(in crate::source_semantics) fn context(
        &mut self,
        position: usize,
        name: &str,
        provider: &str,
    ) {
        self.contexts
            .push((position, name.into(), Some(provider.into())));
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(in crate::source_semantics) fn callback(
        &mut self,
        position: usize,
        origin: &str,
        signature: &crate::draft16::Signature,
    ) {
        self.callbacks.push((
            position,
            CallbackDefinition::Checked(Box::new(crate::draft16::SelectedFunction {
                origin: origin.into(),
                signature: signature.clone(),
            })),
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

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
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
        let argument = match &frame.packed {
            Some(carrier) => self.emit_with_schema_draft(
                "core/composite-pack",
                arguments,
                carrier.clone(),
                call,
                "function-arguments",
                Some(name.to_owned()),
            ),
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

/// Output annotations are resolved once in the declaring environment.
/// Higher-order uses and inlined bodies read the same schema.
struct DocumentFunctionBody {
    node: SyntaxNode,
    result: SchemaDraft,
    outputs: Vec<(String, SchemaDraft)>,
}

/// Descriptor owned by the current document's function and nominal scopes.
pub(in super::super) struct DocumentFunctionPlan {
    parameters: Vec<(String, SchemaDraft)>,
    parameter_order: Vec<String>,
    function_parameters: BTreeMap<usize, FunctionKind>,
    context_parameters: BTreeSet<usize>,
    body: Option<DocumentFunctionBody>,
    recursive: bool,
    contains_check: std::sync::OnceLock<bool>,
}

fn remember_check(
    cached: &std::sync::OnceLock<bool>,
    check: impl FnOnce() -> Result<bool, SourceSemanticError>,
) -> Result<bool, SourceSemanticError> {
    if let Some(result) = cached.get() {
        return Ok(*result);
    }
    let result = check()?;
    let _ = cached.set(result);
    Ok(result)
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
pub(crate) fn function_calls<'a>(
    node: &SyntaxNode,
    machine: impl Fn(&str) -> Option<&'a super::document_fsms::DeclaredFsm>,
) -> Result<BTreeSet<String>, SourceSemanticError> {
    Ok(function_call_sites(node, machine)?.targets)
}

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

#[derive(Clone, Debug)]
pub(in crate::source_semantics) struct LocalFunction {
    pub(super) syntax: SyntaxNode,
    pub(super) calls: BTreeSet<String>,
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

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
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

fn contains_invariant(
    node: &SyntaxNode,
    functions: &BTreeMap<String, LocalFunction>,
    imports: &BTreeMap<String, LinkedSourceFunction>,
    visited: &mut BTreeSet<(DocumentId, Revision, u32)>,
    depth: usize,
) -> Result<bool, SourceSemanticError> {
    if node.kind() == SyntaxKind::InvariantDefine {
        return Ok(true);
    }
    let callees = call_names(node)?;
    for name in callees {
        let (function, functions, imports) = if let Some(imported) = imports.get(&name) {
            (&imported.name, &imported.scope.local_functions, &imported.scope.linked_source_functions)
        } else {
            (&name, functions, imports)
        };
        if let Some(body) = functions.get(function).map(|f| &f.syntax)
            && visited.insert((body.source().document(), body.source().revision(), body.range().start.0))
        {
            if depth >= crate::MAX_CONTROL_DEPTH as usize {
                return Err(SourceSemanticError {
                    code: "source-semantics/function-expansion-depth",
                    message: "function check analysis exceeds the lexical depth limit".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(node),
                });
            }
            if contains_invariant(body, functions, imports, visited, depth + 1)? {
                return Ok(true);
            }
        }
    }
    for child in node.children() {
        if contains_invariant(&child, functions, imports, visited, depth)? {
            return Ok(true);
        }
    }
    Ok(false)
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

fn argument_representation(body: &SchemaBody) -> Option<BuiltinScalarKind> {
    match body {
        SchemaBody::IntegerInterval(interval) => argument_representation(&interval.base_body()),
        SchemaBody::Matrix { element, .. } | SchemaBody::Set { element, .. } => {
            argument_representation(element)
        }
        _ => builtin_schema_for_body(body)
            .and_then(builtin_kind)
            .filter(|&k| is_numeric(k)),
    }
}

fn lift_element_conforms(element: &SchemaBody, parameter: &SchemaDraft) -> bool {
    if element == &parameter.body {
        return true;
    }
    if matches!(
        parameter.body,
        SchemaBody::Matrix { .. } | SchemaBody::Set { .. } | SchemaBody::Dynamic
    ) {
        return false;
    }
    if schema_annotation_accepts(element, &parameter.body) {
        return true;
    }
    let Ok(source) = ResolvedType::from_schema_body(element, &[]) else {
        return false;
    };
    let Ok(target) = ResolvedType::from_schema_body(&parameter.body, &[]) else {
        return false;
    };
    plan_explicit_cast(&source, &target).is_ok_and(|plan| !cast_requires_annotation(&plan.step))
}

pub(super) fn context_parameter(node: &SyntaxNode) -> bool {
    use mech_syntax::document::SyntaxElement;
    node.children_with_tokens()
        .iter()
        .any(|e| matches!(e, SyntaxElement::Token(t) if t.kind() == SyntaxKind::At))
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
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

fn function_parameter(
    builder: &SemanticBuilder,
    node: &SyntaxNode,
) -> Result<(String, SchemaDraft), SourceSemanticError> {
    let (name, annotation) = parameter_annotation(node)?;
    Ok((name, builder.annotation_schema_draft(&annotation)?))
}

fn statement_function_outputs(
    builder: &SemanticBuilder,
    body: &SyntaxNode,
    error: &impl Fn(&'static str, String) -> SourceSemanticError,
    name: &str,
) -> Result<Vec<(String, SchemaDraft)>, SourceSemanticError> {
    let outputs = body
        .children()
        .find(|child| {
            matches!(
                child.kind(),
                SyntaxKind::FunctionOutArg | SyntaxKind::FunctionOutArgs
            )
        })
        .ok_or_else(|| {
            error(
                "source-semantics/missing-function-output",
                format!("function {name} has no output declaration"),
            )
        })?;
    outputs
        .children()
        .filter(|child| child.kind() == SyntaxKind::FunctionArg)
        .map(|node| function_parameter(builder, &node))
        .collect()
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
    // A host sample is still live through immutable aliases and operators.
    // Only closed, stateless producers may enter a function's lexical scope.
    fn closed_document_value(&self, value: PendingValue) -> bool {
        let mut pending = vec![value];
        let mut seen = BTreeSet::new();
        while let Some(edge) = pending.pop() {
            match edge {
                PendingValue::Constant(_) => {}
                PendingValue::Node(id) => {
                    if !seen.insert(id) {
                        continue;
                    }
                    let node = &self.nodes[id as usize];
                    let PendingNodeBody::Operation {
                        requirement: None,
                        contract,
                        ..
                    } = &node.body
                    else {
                        return false;
                    };
                    if node.state.is_some()
                        || contract
                            .as_ref()
                            .is_some_and(|c| c.interaction != mech_core::ExternalInteraction::Pure)
                    {
                        return false;
                    }
                    pending.extend(node.inputs.iter().copied());
                }
                _ => return false,
            }
        }
        true
    }

    pub(in super::super) fn require_function_local_binding(
        &self,
        name: &str,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if let Some(function) = self.active_functions.last() {
            if matches!(
                self.document_bindings.get(name),
                Some(PendingBinding::MutableState(_) | PendingBinding::MutableLocal(_))
            ) {
                return Err(SourceSemanticError {
                    code: "source-semantics/mutable-function-capture",
                    message: format!(
                        "function {function} cannot capture mutable document state {name}"
                    ),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            if let Some(PendingBinding::Value(_)) = self.document_bindings.get(name) {
                return Err(SourceSemanticError {
                    code: "source-semantics/live-function-capture",
                    message: format!(
                        "function {function} cannot capture {name}. Pass live values and contexts explicitly"
                    ),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            return Err(SourceSemanticError {
                code: "source-semantics/unbound-function-input",
                message: format!("function {function} references undeclared local {name}"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        Ok(())
    }

    fn document_function_plan(
        &mut self,
        name: &str,
    ) -> Result<Arc<DocumentFunctionPlan>, SourceSemanticError> {
        if let Some(plan) = self.document_function_plans.get(name) {
            return Ok(Arc::clone(plan));
        }
        let function = &self.local_functions[name].syntax;
        let mut parameters = Vec::new();
        let mut parameter_order = Vec::new();
        let mut function_parameters = BTreeMap::new();
        let mut context_parameters = BTreeSet::new();
        for Formal {
            name: parameter,
            annotation,
            context,
        } in formal_inputs(function)?
        {
            if context {
                context_parameters.insert(parameter_order.len());
            } else if let Some(kind) = self.function_kind_annotation(&annotation)? {
                function_parameters.insert(parameter_order.len(), kind);
            } else {
                parameters.push((parameter.clone(), self.annotation_schema_draft(&annotation)?));
            }
            parameter_order.push(parameter);
        }
        let body = function
            .children()
            .find(|child| {
                matches!(
                    child.kind(),
                    SyntaxKind::FunctionDefineExpression
                        | SyntaxKind::FunctionDefineStatements
                        | SyntaxKind::FunctionDefineMatchArms
                )
            })
            .map(|node| {
                let error = |code, message| callable_error(&node, code, message);
                let (result, outputs) = if node.kind() == SyntaxKind::FunctionDefineStatements {
                    let outputs = statement_function_outputs(self, &node, &error, name)?;
                    let mut seen = BTreeSet::new();
                    for (output, _) in &outputs {
                        if !seen.insert(output) {
                            return Err(error(
                                "source-semantics/duplicate-function-output",
                                format!("output {output} is declared twice"),
                            ));
                        }
                    }
                    (statement_function_result(&outputs, &node)?, outputs)
                } else {
                    let annotation = node
                        .children()
                        .find_map(KindAnnotationSyntax::cast)
                        .ok_or_else(|| {
                            error(
                                "source-semantics/missing-function-output",
                                format!("function {name} has no output kind"),
                            )
                        })?;
                    (self.annotation_schema_draft(&annotation)?, Vec::new())
                };
                Ok(DocumentFunctionBody {
                    node,
                    result,
                    outputs,
                })
            })
            .transpose()?;
        let plan = Arc::new(DocumentFunctionPlan {
            parameters,
            parameter_order,
            function_parameters,
            context_parameters,
            body,
            recursive: recursive(name, |key| self.local_functions.get(key).map(|f| &f.calls)),
            contains_check: std::sync::OnceLock::new(),
        });
        self.document_function_plans
            .insert(name.to_owned(), Arc::clone(&plan));
        Ok(plan)
    }

    pub(in super::super) fn document_receiver_matches(
        &mut self,
        name: &str,
        actual: &SchemaDraft,
        arity: usize,
        syntax: &SyntaxNode,
    ) -> Result<bool, SourceSemanticError> {
        if let Some(function) = self.bound_source_callable(name) {
            let [receiver, ..] = function.kind.parameters.as_ref() else { return Ok(false); };
            return Ok(function.kind.parameters.len() == arity && callable_kind_accepts(actual, receiver));
        }
        if let Some(function) = self.linked_source_functions.get(name).cloned() {
            return function.in_defining_scope(self, |builder, name| {
                builder.document_receiver_matches(name, actual, arity, syntax)
            });
        }
        let plan = self.document_function_plan(name)?;
        let Some((_, parameter)) = plan.parameters.first() else { return Ok(false); };
        if plan.parameter_order.len() != arity
            || plan.function_parameters.contains_key(&0)
            || plan.context_parameters.contains(&0)
            || matches!(actual.body, SchemaBody::Dynamic)
        {
            return Ok(false);
        }
        let specialized;
        let parameter = if parameter.dimension_parameters.is_empty() {
            parameter
        } else {
            let Ok(schema) = specialize_annotation_dimensions(actual, parameter, syntax) else { return Ok(false); };
            specialized = schema;
            &specialized
        };
        Ok(actual == parameter
            || schema_annotation_accepts(&actual.body, &parameter.body)
            || annotation_shape_identity::equivalent(actual, parameter))
    }

    fn emit_document_body(
        &mut self,
        name: &str,
        plan: &DocumentFunctionPlan,
        inputs: Vec<PendingValue>,
        callbacks: BTreeMap<String, SourceCallable>,
        contexts: BTreeMap<String, String>,
        call: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let error = |code, message: String| SourceSemanticError {
            code,
            message,
            anchor: SourceSemanticAnchor::for_node(call),
        };
        if callbacks.len() != plan.function_parameters.len()
            || contexts.len() != plan.context_parameters.len()
            || inputs.len() != plan.parameters.len()
        {
            return Err(callable_error(
                call, "source-semantics/missing-call-argument",
                format!("function {name} requires all declared function arguments"),
            ));
        }
        let parameters = &plan.parameters;
        let selected = inputs;
        // A numeric store can round. At a Draft 16 call the entire
        // argument representation must fit, even for a known small value.
        // Check before either recursive capture or inlining can convert it.
        for ((parameter, expected), &argument) in parameters.iter().zip(&selected) {
            if matches!(argument, PendingValue::UnresolvedEmpty(_)) {
                continue;
            }
            let actual = self.schema_draft_of(argument)?;
            if let (Some(from), Some(to)) = (
                argument_representation(&actual.body),
                argument_representation(&expected.body),
            ) && !mech_core::permitted_conversion(
                &resolved_builtin_type(from, call)?,
                &resolved_builtin_type(to, call)?,
            ) {
                return Err(error(
                    "source-semantics/lossy-function-argument",
                    format!(
                        "{} cannot be passed losslessly to {name} parameter {parameter} of kind {}. Convert in an explicit binding first.",
                        from.canonical_name(),
                        to.canonical_name(),
                    ),
                ));
            }
        }
        let declaration = plan.body.as_ref().ok_or_else(|| {
            error(
                "source-semantics/unsupported-function-body",
                "canonical function has no supported body".to_owned(),
            )
        })?;
        let body = &declaration.node;
        let bindings = RecursiveBindings::document(&plan.parameter_order, &callbacks, &contexts);
        if self.active_functions.iter().any(|active| active == name) {
            let arguments = parameters
                .iter()
                .zip(selected)
                .map(|((_, schema), input)| {
                    self.conform_schema_draft(
                        input,
                        schema,
                        call,
                        "source-semantics/incompatible-function-argument",
                        "recursive argument does not satisfy its declared kind",
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            return self.emit_recursive_call(name, bindings, arguments, call);
        }
        if self.enclosing_function_depth + self.active_functions.len() >= crate::MAX_CONTROL_DEPTH as usize {
            return Err(error(
                "source-semantics/function-expansion-depth",
                format!("function {name} exceeds the lexical expansion depth"),
            ));
        }
        // Resolve immutable names from the defining document's already-produced
        // bindings. Caller-local bindings never participate in this environment.
        // Parameter insertion below deliberately shadows these document globals.
        let mut local_bindings = self
            .document_bindings
            .iter()
            .filter_map(|(name, binding)| match binding {
                PendingBinding::Value(value) if self.closed_document_value(*value) => {
                    Some((name.clone(), PendingBinding::Value(*value)))
                }
                _ => None,
            })
            .collect::<BTreeMap<_, _>>();
        for parameter in callbacks.keys() {
            local_bindings.remove(parameter);
        }
        let parameter_names = plan.parameter_order.iter().cloned().collect();
        let mut arguments = selected;
        let mut lifted_argument = None;
        // Conform every non-broadcast argument before opening the generator.
        // This evaluates each capture once, even for an empty matrix and
        // regardless of which argument supplies the shape.
        for (index, ((_, schema), input)) in parameters.iter().zip(&mut arguments).enumerate() {
            let actual = self.schema_draft_of(*input)?;
            let accepts_element = |element: &SchemaBody| {
                schema.dimension_parameters.is_empty() && lift_element_conforms(element, schema)
            };
            let Some((element, output)) = PatternLiftOutput::collection(
                actual.as_ref(),
                parameters.len() == 1,
                accepts_element,
            ) else {
                *input = self.conform_schema_draft(
                    *input,
                    schema,
                    call,
                    "source-semantics/incompatible-function-argument",
                    "function argument does not satisfy its declared kind",
                )?;
                continue;
            };
            if lifted_argument.is_some() {
                return Err(error(
                    "source-semantics/incompatible-function-argument",
                    format!("{name} cannot implicitly combine multiple matrix arguments"),
                ));
            }
            lifted_argument = Some((index, element, output));
        }
        let lifted_collection = if let Some((index, element, output)) = lifted_argument {
            let element = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: element,
            };
            let (lift, item) = self.begin_pattern_lift(arguments[index], &element, output, call)?;
            arguments[index] = self.conform_schema_draft(
                item,
                &parameters[index].1,
                call,
                "source-semantics/incompatible-function-argument",
                "function argument does not satisfy its declared kind",
            )?;
            Some(lift)
        } else {
            None
        };
        for ((parameter, _), &value) in parameters.iter().zip(&arguments) {
            local_bindings.insert(parameter.clone(), PendingBinding::Value(value));
        }
        let caller_bindings = std::mem::replace(&mut self.bindings, local_bindings);
        let caller_callables = std::mem::replace(&mut self.callable_bindings, callbacks);
        let caller_contexts = std::mem::replace(&mut self.context_bindings, contexts);
        let caller_definitions = std::mem::replace(&mut self.scope_definitions, parameter_names);
        let caller_external = std::mem::take(&mut self.external_definitions);
        self.active_functions.push(name.to_owned());
        if lifted_collection.is_some() {
            self.comprehension_depth += 1;
        }
        // Function-local mutation versions local values. It must not allocate
        // retained document state or make a pure call depend on its last visit.
        self.local_mutation_depth += 1;
        let result = (|| {
            if body.kind() == SyntaxKind::FunctionDefineMatchArms {
                return self.inline_pattern_function_body(
                    name,
                    body,
                    &declaration.result,
                    &arguments,
                    call,
                    plan.recursive.then_some(bindings),
                );
            }
            let compile = |builder: &mut Self| match body.kind() {
                SyntaxKind::FunctionDefineExpression => {
                    builder.inline_expression_function_body(name, body, &declaration.result)
                }
                SyntaxKind::FunctionDefineStatements => builder.inline_statement_function_body(
                    name,
                    body,
                    &declaration.outputs,
                    call,
                    &error,
                ),
                _ => unreachable!("only function bodies enter a declaration plan"),
            };
            // A selected body already orders its checks, but recursion needs
            // a new argument frame at any depth. Never move a later closed
            // expression to activation ahead of the invocation's checks.
            if plan.recursive
                || (self.control_depth == 0
                    && (!plan.function_parameters.is_empty()
                        || remember_check(&plan.contains_check, || {
                            contains_invariant(
                                body,
                                &self.local_functions,
                                &self.linked_source_functions,
                                &mut BTreeSet::new(),
                                0,
                            )
                        })?))
            {
                self.inline_function_body_frame(
                    name,
                    body,
                    parameters,
                    &arguments,
                    call,
                    declaration.result.clone(),
                    &error,
                    plan.recursive.then_some(bindings),
                    |builder, _| compile(builder),
                )
            } else {
                compile(self)
            }
        })();
        self.local_mutation_depth -= 1;
        let result = if let Some(lift) = lifted_collection {
            self.comprehension_depth -= 1;
            self.control_depth -= 1;
            result.and_then(|result| self.finish_pattern_lift(lift, result, name, call))
        } else {
            result
        };
        self.active_functions.pop();
        self.bindings = caller_bindings;
        self.callable_bindings = caller_callables;
        self.context_bindings = caller_contexts;
        self.scope_definitions = caller_definitions;
        self.external_definitions = caller_external;
        result
    }

    fn inline_expression_function_body(
        &mut self,
        name: &str,
        body: &SyntaxNode,
        expected: &SchemaDraft,
    ) -> Result<PendingValue, SourceSemanticError> {
        let expression = body
            .children()
            .find_map(ExpressionSyntax::cast)
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/missing-function-output",
                message: format!("function {name} has no result expression"),
                anchor: SourceSemanticAnchor::for_node(body),
            })?;
        let value = self
            .expression_with_expected(&expression, Some(ExpectedSchema::Value(expected)))?
            .0;
        self.conform_schema_draft(
            value,
            expected,
            expression.syntax(),
            "source-semantics/incompatible-function-output",
            "function result does not satisfy its declared kind",
        )
    }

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

    fn inline_statement_function_body(
        &mut self,
        name: &str,
        body: &SyntaxNode,
        outputs: &[(String, SchemaDraft)],
        call: &SyntaxNode,
        error: &impl Fn(&'static str, String) -> SourceSemanticError,
    ) -> Result<PendingValue, SourceSemanticError> {
        let mut units = Vec::new();
        let mut exports = Vec::new();
        for statement in body
            .children()
            .filter(|child| child.kind() == SyntaxKind::Statement)
        {
            collect_document_units(&statement, &mut units, &mut exports)?;
        }
        let mut bindings = self.bindings.keys().cloned().collect();
        declare_document_inputs(self, &units, &mut bindings)?;
        // Header output kinds are lexical expectations for their direct
        // definitions, so empty/compound literals can lower before final
        // return conformance. Nested calls supply their own headers instead
        // of inheriting this map from an ambient builder field.
        let expected_bindings = outputs.iter().cloned().collect();
        compile_document_units_with_definition_context(
            self,
            units,
            &bindings,
            &mut Vec::new(),
            false,
            &expected_bindings,
        )?;
        let mut values = Vec::new();
        for (output, schema) in outputs {
            if !self.scope_definitions.contains(output) {
                return Err(error(
                    "source-semantics/undefined-function-output",
                    format!("function {name} does not define output {output}"),
                ));
            }
            let binding = self.bindings.get(output).copied().ok_or_else(|| {
                error(
                    "source-semantics/undefined-function-output",
                    format!("function {name} does not define output {output}"),
                )
            })?;
            let value = self.read_document_binding(binding, call)?;
            values.push(self.conform_schema_draft(
                value,
                schema,
                call,
                "source-semantics/incompatible-function-output",
                "function output does not satisfy its declared kind",
            )?);
        }
        if let [value] = values.as_slice() {
            return Ok(*value);
        }
        let mut dimensions = Vec::new();
        let schemas = values
            .iter()
            .map(|value| {
                embed_schema_draft(
                    self.schema_draft_of(*value)?.as_ref(),
                    &mut dimensions,
                    SourceSemanticAnchor::for_node(call),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.emit_with_schema_draft(
            "core/composite-pack",
            values,
            SchemaDraft {
                dimension_parameters: dimensions.into_boxed_slice(),
                body: SchemaBody::Tuple(schemas.into_boxed_slice()),
            },
            call,
            "function-outputs",
            Some(name.to_owned()),
        ))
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

    fn inline_pattern_function_body(
        &mut self,
        name: &str,
        body: &SyntaxNode,
        expected: &SchemaDraft,
        arguments: &[PendingValue],
        call: &SyntaxNode,
        recursive: Option<RecursiveBindings>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let scrutinee = if let [argument] = arguments {
            *argument
        } else {
            let mut dimensions = Vec::new();
            let elements = arguments
                .iter()
                .map(|argument| {
                    function_argument_shape::embed(
                        self.schema_draft_of(*argument)?.as_ref(),
                        &mut dimensions,
                        SourceSemanticAnchor::for_node(call),
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            self.emit_with_schema_draft(
                "core/composite-pack",
                arguments.to_vec(),
                SchemaDraft {
                    dimension_parameters: dimensions.into_boxed_slice(),
                    body: SchemaBody::Tuple(elements.into_boxed_slice()),
                },
                call,
                "function-arguments",
                Some(name.to_owned()),
            )
        };
        let arms = body
            .children()
            .filter(|child| child.kind() == SyntaxKind::FunctionMatchArm)
            .map(|arm| {
                let pattern = arm.children().find_map(PatternSyntax::cast);
                let value = arm
                    .children()
                    .find_map(ExpressionSyntax::cast)
                    .ok_or_else(|| SourceSemanticError {
                        code: "source-semantics/missing-function-arm-value",
                        message: format!("function {name} has an arm without a value"),
                        anchor: SourceSemanticAnchor::for_node(&arm),
                    })?;
                Ok(SourceMatchArm {
                    pattern,
                    guard: None,
                    body: SourceMatchBody::Expression(value),
                    syntax: arm,
                })
            })
            .collect::<Result<Vec<_>, SourceSemanticError>>()?;
        if recursive.is_some() {
            for arm in &arms {
                if let Some(parameter) = recursive_arm_capture(
                    arm.pattern.as_ref(),
                    None,
                    arm.body.syntax(),
                    self.scope_definitions.iter().map(String::as_str),
                )? {
                    return Err(SourceSemanticError::recursive_capture(
                        name,
                        &parameter,
                        &arm.syntax,
                    ));
                }
            }
        }
        let result = self.with_pattern_frame(
            name,
            expected.clone(),
            scrutinee,
            arguments.len() != 1,
            recursive,
            |builder, partial| {
                builder.lower_match_expression(
                    scrutinee,
                    &arms,
                    body,
                    partial,
                    Some(expected),
                    false,
                )
            },
        )?;
        self.conform_schema_draft(
            result,
            expected,
            call,
            "source-semantics/incompatible-function-output",
            "function output does not satisfy its declared kind",
        )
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

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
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
        ] {
            assert_eq!(
                references_variable(expression(source).syntax(), "n").unwrap(),
                captures_n,
                "{source}"
            );
        }
    }
}
