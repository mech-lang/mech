//! Link a callable in its defining document's lexical scope.
use super::*;

#[derive(Clone)]
pub(in super::super) struct LinkedSourceFunction {
    pub(super) name: String,
    pub(super) scope: Arc<LinkedSourceScope>,
}

#[derive(Clone)]
pub(super) struct LinkedSourceScope {
    root: Option<usize>,
    document_bindings: BTreeMap<String, PendingBinding>,
    input_by_name: BTreeMap<String, u32>,
    input_declarations: BTreeMap<String, SchemaDraft>,
    input_schema_overrides: BTreeMap<String, SchemaDraft>,
    declared_kinds: BTreeMap<String, SchemaDraft>,
    declared_variants: BTreeMap<String, Vec<DeclaredEnumVariant>>,
    pub(super) local_functions: BTreeMap<String, SyntaxNode>,
    pub(super) linked_source_functions: BTreeMap<String, LinkedSourceFunction>,
    local_fsms: BTreeMap<String, document_fsms::DeclaredFsm>,
    function_environment: Option<crate::FunctionEnvironment>,
    function_imports: BTreeSet<String>,
    resolved_source_modules: BTreeSet<String>,
}

impl LinkedSourceScope {
    pub(super) fn capture(builder: &SemanticBuilder, root: usize) -> Self {
        Self::capture_bindings(builder, Some(root), &builder.bindings)
    }

    pub(super) fn capture_callable(builder: &SemanticBuilder) -> Self {
        Self::capture_bindings(builder, builder.linked_function_root, &builder.document_bindings)
    }

    fn capture_bindings(
        builder: &SemanticBuilder,
        root: Option<usize>,
        bindings: &BTreeMap<String, PendingBinding>,
    ) -> Self {
        Self {
            root,
            document_bindings: bindings.clone(),
            input_by_name: builder.input_by_name.clone(),
            input_declarations: builder.input_declarations.clone(),
            input_schema_overrides: builder.input_schema_overrides.clone(),
            declared_kinds: builder.declared_kinds.clone(),
            declared_variants: builder.declared_variants.clone(),
            local_functions: builder.local_functions.clone(),
            linked_source_functions: builder.linked_source_functions.clone(),
            local_fsms: builder.local_fsms.clone(),
            function_environment: builder.function_environment.clone(),
            function_imports: builder.function_imports.clone(),
            resolved_source_modules: builder.resolved_source_modules.clone(),
        }
    }

    fn swap(&mut self, builder: &mut SemanticBuilder) {
        use std::mem::swap;
        swap(&mut self.root, &mut builder.linked_function_root);
        swap(&mut self.document_bindings, &mut builder.document_bindings);
        swap(&mut self.input_by_name, &mut builder.input_by_name);
        swap(
            &mut self.input_declarations,
            &mut builder.input_declarations,
        );
        swap(
            &mut self.input_schema_overrides,
            &mut builder.input_schema_overrides,
        );
        swap(&mut self.declared_kinds, &mut builder.declared_kinds);
        swap(&mut self.declared_variants, &mut builder.declared_variants);
        swap(&mut self.local_functions, &mut builder.local_functions);
        swap(
            &mut self.linked_source_functions,
            &mut builder.linked_source_functions,
        );
        swap(&mut self.local_fsms, &mut builder.local_fsms);
        swap(
            &mut self.function_environment,
            &mut builder.function_environment,
        );
        swap(&mut self.function_imports, &mut builder.function_imports);
        swap(
            &mut self.resolved_source_modules,
            &mut builder.resolved_source_modules,
        );
    }
}

impl LinkedSourceFunction {
    pub(in super::super) fn has_same_definition(&self, other: &Self) -> bool {
        self.name == other.name && Arc::ptr_eq(&self.scope, &other.scope)
    }

    pub(super) fn in_defining_scope<T>(
        &self,
        builder: &mut SemanticBuilder,
        compile: impl FnOnce(&mut SemanticBuilder, &str) -> Result<T, SourceSemanticError>,
    ) -> Result<T, SourceSemanticError> {
        let plans = std::mem::take(&mut builder.document_function_plans);
        let callbacks = std::mem::take(&mut builder.callable_bindings);
        let functions = std::mem::take(&mut builder.active_functions);
        let loops = std::mem::take(&mut builder.active_recursive_outputs);
        // The resolver rejects dependency cycles, so an imported callable
        // cannot recurse into an active function in the calling document.
        // Still count all callers against the existing lexical depth limit.
        builder.enclosing_function_depth += functions.len();
        let mut scope = (*self.scope).clone();
        scope.swap(builder);
        let result = compile(builder, &self.name);
        scope.swap(builder);
        builder.enclosing_function_depth -= functions.len();
        builder.active_functions = functions;
        builder.active_recursive_outputs = loops;
        builder.document_function_plans = plans;
        builder.callable_bindings = callbacks;
        result
    }
}

impl SemanticBuilder {
    pub(in super::super) fn has_document_callable(&self, name: &str) -> bool {
        self.bound_source_callable(name).is_some()
            || self.local_functions.contains_key(name)
            || self.linked_source_functions.contains_key(name)
    }
}
