//! Selected state updates use the maintained selection and assignment operations.

use super::*;

impl AssignmentPlace {
    fn field(base: PendingValue, selector: PendingValue) -> Self {
        Self {
            base,
            selectors: vec![selector],
            operation: "core/assign/collection-entry",
        }
    }

    /// The resident owner widens each visited lane to the incoming
    /// representation, then checks the stored value before another visit.
    pub(in super::super) fn accepts_arithmetic(
        &self,
        k: &crate::draft16::NumericKind,
        operator: CanonicalOperator,
        plan: &mech_core::type_system::quantity::ResolvedBinary<crate::draft16::Number>,
        linear: bool,
        matrix_rhs: bool,
    ) -> bool {
        use crate::draft16::Repr;
        use mech_core::type_system::quantity::OperandStep::{FixedExponent, Keep, Promote};
        let (Some(incoming), Some(result)) = (plan.right.kind(), plan.result.kind()) else {
            return false;
        };
        if k.interval.is_some() || !plan.residual.is_scalar() {
            return false;
        }
        if linear {
            // The indexed kernel charges each occurrence before publishing
            // the candidate, including repeated uses of a scalar exponent.
            if !matrix_rhs
                && operator == CanonicalOperator::Power
                && plan.steps == [Keep; 2]
                && k == incoming
                && k == result
                && matches!(k.repr, Repr::C32 | Repr::C64)
            {
                return true;
            }
            return matches!(
                operator,
                CanonicalOperator::Add | CanonicalOperator::Subtract
            ) && plan.steps == [Keep; 2]
                && k.repr.is_float()
                && k == result
                && matrix_rhs;
        }
        if self.operation == "core/assign/nested"
            && operator == CanonicalOperator::Power
            && k.repr == Repr::R64
            && incoming.repr == Repr::I32
            && k == result
            && matches!(plan.steps, [Keep, FixedExponent(_)])
        {
            return true;
        }
        let repr = result.repr;
        matches!(operator, CanonicalOperator::Add | CanonicalOperator::Subtract
            | CanonicalOperator::Multiply | CanonicalOperator::Divide | CanonicalOperator::Power)
            && (repr.is_float() || repr.is_integer()
                || ((repr == Repr::C32 || (cfg!(feature = "c64") && repr == Repr::C64))
                    && plan.steps == [Keep; 2]))
            && k.unit == result.unit
            // Integer result intervals describe the checked arithmetic.
            // The destination check still runs on each converted lane.
            && result.interval.as_ref().is_none_or(|bounds| result.repr.domain().is_some_and(|domain| bounds.is_subset_of(&domain)))
            && match plan.steps {
                [Keep, Keep] => k.repr == repr && incoming.repr == repr,
                [Promote(to), Keep] => to == repr && incoming.repr == repr && k.repr.lossless_to(repr),
                [Keep, Promote(to)] => !matrix_rhs && to == repr && k.repr == repr && incoming.repr.lossless_to(repr),
                _ => false,
            }
    }

    fn inputs(self, replacement: PendingValue) -> Vec<PendingValue> {
        let mut inputs = vec![self.base, replacement];
        inputs.extend(self.selectors);
        inputs
    }
}

impl MatrixAssignment {
    pub(in super::super) fn new(
        builder: &SemanticBuilder,
        base: PendingValue,
    ) -> Result<Self, SourceSemanticError> {
        Ok(Self {
            place: AssignmentPlace {
                base,
                selectors: Vec::new(),
                operation: "core/assign/nested",
            },
            schema: builder.schema_draft_of(base)?,
            projected: base,
            pending: Vec::new(),
        })
    }

    pub(in super::super) fn view(&mut self, builder: &mut SemanticBuilder) -> PendingValue {
        for (mut selection, syntax) in self.pending.drain(..) {
            selection.inputs.insert(0, self.projected);
            self.projected = builder.emit_selection(selection, &syntax);
        }
        self.projected
    }

    pub(in super::super) fn push(
        &mut self,
        builder: &mut SemanticBuilder,
        selectors: Vec<Option<PendingValue>>,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let selectors = if matches!(self.schema.body, SchemaBody::Matrix { .. })
            && builder.coordinate_pair_selector(&selectors)?.is_some()
        {
            let view = self.view(builder);
            builder.lower_coordinate_selector(view, selectors, syntax)?
        } else {
            selectors
        };
        let mode = match selectors.as_slice() {
            [None] => 1,
            [Some(_)] => 2,
            [Some(_), None] => 3,
            [None, Some(_)] => 4,
            [Some(_), Some(_)] => 5,
            [None, None] => 6,
            _ => {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "invalid matrix selection arity".into(),
                ));
            }
        };
        let (operation, inputs, schema) =
            builder.prepare_selection_schema(self.schema.clone(), selectors, syntax)?;
        self.place
            .selectors
            .push(builder.constant_exact(SchemaBody::Index, ValueDataDraft::Index(mode)));
        self.place.selectors.extend_from_slice(&inputs);
        self.schema = schema.clone().into();
        self.pending.push((
            PendingSelection {
                operation,
                inputs,
                schema,
            },
            syntax.clone(),
        ));
        Ok(())
    }
}

impl SemanticBuilder {
    pub(in super::super) fn addressed_field(
        &mut self,
        base: PendingValue,
        name: &str,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, AssignmentPlace), SourceSemanticError> {
        let (value, selector) = self.project_field(base, name, syntax)?;
        Ok((value, AssignmentPlace::field(base, selector)))
    }

    pub(in super::super) fn map_replace_call(
        &mut self,
        receiver: Option<PendingValue>,
        arguments: &[ExpressionSyntax],
        names: &[String],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let error = |code, message: &str| SourceSemanticError {
            code,
            message: message.to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        let (map, key, value) = match (receiver, arguments) {
            (Some(map), [key, value]) => (map, key, value),
            (None, [map, key, value]) => (self.expression(map)?.0, key, value),
            _ => return Err(error(
                "source-semantics/incompatible-call-arity",
                "map replacement takes a map, a key, and a value",
            )),
        };
        if names.iter().any(|name| !name.is_empty()) {
            return Err(error(
                "source-semantics/invalid-call-argument",
                "map replacement takes positional arguments",
            ));
        }
        let map_schema = self.schema_draft_of(map)?;
        let SchemaBody::Map { key: key_kind, .. } = &map_schema.body else {
            return Err(error(
                "source-semantics/incompatible-replacement-kind",
                "map replacement requires a map",
            ));
        };
        let key_kind = comprehension::canonical_component_schema_draft(&map_schema, key_kind, key.syntax())?;
        let key = self.expression_with_expected(key, Some(ExpectedSchema::CallArgument(&key_kind)))?.0;
        let (_, selected, place) =
            self.document_assignment_selection(map, vec![Some(key)], syntax, false)?;
        let replacement = self.expression_with_expected(value, Some(ExpectedSchema::CallArgument(&selected)))?.0;
        let replacement = self.conform_assignment_value(replacement, selected, value.syntax())?;
        self.emit_addressed_update(place, replacement, syntax)
    }

    fn emit_indexed_compound(
        &mut self,
        place: AssignmentPlace,
        replacement: PendingValue,
        arithmetic: &str,
        selected_schema: SchemaDraft,
        statement: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        // A gather followed by arithmetic and replacement loses repeated
        // selector occurrences. Carry the update into the addressed RMW
        // owner so each occurrence reads the current candidate value.
        let declaration = self.source_type_declaration(arithmetic).map_err(|_| {
            internal(
                SourceSemanticAnchor::for_node(statement),
                format!("assignment operation {arithmetic} has no maintained type declaration"),
            )
        })?;
        let (inputs, _) = self.resolve_declared_call_with_destination(
            arithmetic,
            vec![place.base, replacement],
            statement,
            declaration,
            Some(selected_schema),
        )?;
        self.emit_resolved_indexed_compound(place, inputs[1], arithmetic, statement)
    }

    /// Both callers have resolved the operand representations. Re-running
    /// overload resolution here could change an already checked store.
    pub(in super::super) fn emit_resolved_indexed_compound(
        &mut self,
        place: AssignmentPlace,
        replacement: PendingValue,
        arithmetic: &str,
        statement: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema = self.schema_draft_of(place.base)?;
        let operation = format!(
            "{}/{}",
            place.operation,
            arithmetic.strip_prefix("math/").unwrap()
        );
        let inputs = place.inputs(replacement);
        self.emit_checked_operation(&operation, inputs, schema, statement, "state-update", None)
    }

    pub(in super::super) fn emit_addressed_update(
        &mut self,
        place: AssignmentPlace,
        replacement: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema = self.schema_draft_of(place.base)?;
        let operation = place.operation;
        let inputs = place.inputs(replacement);
        Ok(self.emit_with_schema_draft(operation, inputs, schema, syntax, "state-update", None))
    }

    /// A transition-local mutable binding is an SSA value, not retained
    /// document state. Each write consumes the preceding local version.
    pub(super) fn document_local_assignment(
        &mut self,
        name: &str,
        current: PendingValue,
        target: &SliceRefSyntax,
        expression: &ExpressionSyntax,
        arithmetic: Option<CanonicalOperator>,
        statement: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let expected = self.schema_draft_of(current)?;
        let mut value = if let Some(subscripts) = target.subscripts() {
            self.document_selected_update(
                current,
                &subscripts.items(),
                expression,
                arithmetic,
                statement,
            )?
        } else {
            self.place_expression(current, expression, &expected, arithmetic, statement)?
        };
        value = self.conform_schema_draft(
            value,
            &expected,
            expression.syntax(),
            "source-semantics/incompatible-assignment-kind",
            "assignment value does not satisfy the local binding's schema",
        )?;
        self.bindings
            .insert(name.to_owned(), PendingBinding::MutableLocal(value));
        Ok(value)
    }

    pub(super) fn document_selected_update(
        &mut self,
        base: PendingValue,
        items: &[SubscriptItemSyntax],
        expression: &ExpressionSyntax,
        arithmetic: Option<CanonicalOperator>,
        statement: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        // Descend with the unevaluated RHS. Each selector is lowered once
        // and only the selected place can guide its replacement.
        let Some((item, remaining)) = items.split_first() else {
            let expected = self.schema_draft_of(base)?;
            let replacement =
                self.place_expression(base, expression, &expected, arithmetic, statement)?;
            return self.conform_assignment_value(
                replacement,
                expected.into(),
                expression.syntax(),
            );
        };
        let schema = self.schema_draft_of(base)?;
        if !matches!(
            schema.body,
            SchemaBody::Matrix { .. }
                | SchemaBody::Record(_)
                | SchemaBody::Table { .. }
                | SchemaBody::Tuple(_)
                | SchemaBody::Map { .. }
        ) {
            return Err(SourceSemanticError::assignment_selection(item.syntax()));
        }
        if items.len() > 1
            && arithmetic.is_some()
            && matches!(&schema.body, SchemaBody::Matrix { element, .. }
                if !matches!(element.as_ref(), SchemaBody::Matrix { .. } | SchemaBody::Record(_) | SchemaBody::Table { .. } | SchemaBody::Tuple(_) | SchemaBody::Map { .. }))
            && items.iter().all(|item| {
                matches!(
                    item,
                    SubscriptItemSyntax::Bracket(_) | SubscriptItemSyntax::Brace(_)
                )
            })
        {
            let mut destination = MatrixAssignment::new(self, base)?;
            for item in items {
                let values = match item {
                    SubscriptItemSyntax::Bracket(bracket) => bracket.values(),
                    SubscriptItemSyntax::Brace(brace) => brace.values(),
                    _ => unreachable!("only bracket and brace selectors"),
                };
                let selectors = self.subscript_values_with(&values, |builder| {
                    Ok(Some(destination.view(builder)))
                })?;
                destination.push(self, selectors, item.syntax())?;
            }
            let replacement = self.store_input(expression, &destination.schema, true)?;
            return self.emit_indexed_compound(
                destination.place,
                replacement,
                operator_name(arithmetic.unwrap()).0,
                destination.schema.into_owned(),
                statement,
            );
        }
        let read_selection = !remaining.is_empty()
            || (arithmetic.is_some() && !matches!(schema.body, SchemaBody::Matrix { .. }));
        let (selected, selected_schema, place) = match item {
            SubscriptItemSyntax::Bracket(bracket) => {
                let selectors = self.subscript_values(base, &bracket.values())?;
                self.document_assignment_selection(base, selectors, item.syntax(), read_selection)?
            }
            SubscriptItemSyntax::Brace(brace) => {
                let selectors = self.subscript_values(base, &brace.values())?;
                self.document_assignment_selection(base, selectors, item.syntax(), read_selection)?
            }
            SubscriptItemSyntax::Dot(dot) => {
                let field = self.required(dot.identifier(), dot.syntax(), "a selected field")?;
                let name = node_text(field.syntax())?;
                let (selected, place) = self.addressed_field(base, &name, item.syntax())?;
                (
                    Some(selected),
                    self.schema_draft_of(selected)?.into_owned(),
                    place,
                )
            }
            SubscriptItemSyntax::DotInteger(dot) => {
                let integer = self.required(dot.integer(), dot.syntax(), "a selected ordinal")?;
                let text = canonical_numeric_text(integer.syntax())?;
                let suffix = integer_literal_suffix(&integer)?;
                let (schema, data) = decode_number(&text, None, suffix)
                    .ok_or_else(|| missing_kind_child(dot.syntax(), "a valid selected ordinal"))?;
                let selector = self.constant(schema, data);
                self.document_assignment_selection(
                    base,
                    vec![Some(selector)],
                    item.syntax(),
                    read_selection,
                )?
            }
            SubscriptItemSyntax::Swizzle(swizzle) => {
                let names = swizzle
                    .identifiers()
                    .map(|name| node_text(name.syntax()))
                    .collect::<Result<Vec<_>, _>>()?;
                let selected = self.select_fields(base, &names, item.syntax())?;
                let replacement = self.document_selected_update(
                    selected, remaining, expression, arithmetic, statement,
                )?;
                return self.replace_fields(base, &names, replacement, item.syntax(), statement);
            }
        };
        if remaining.is_empty()
            && let Some(arithmetic) = arithmetic
            && matches!(schema.body, SchemaBody::Matrix { .. })
            && matches!(
                place.operation,
                "core/assign/indexed-axis"
                    | "core/assign/indexed-rows"
                    | "core/assign/indexed-columns"
                    | "core/assign/indexed-rectangle"
            )
        {
            let replacement = self.store_input(expression, &selected_schema, true)?;
            return self.emit_indexed_compound(
                place,
                replacement,
                operator_name(arithmetic).0,
                selected_schema,
                statement,
            );
        }
        let replacement = if remaining.is_empty() && arithmetic.is_none() {
            let replacement = self.store_input(expression, &selected_schema, false)?;
            self.conform_assignment_value(replacement, selected_schema, expression.syntax())?
        } else {
            self.document_selected_update(
                selected.expect("nested and arithmetic assignments retain the selected read"),
                remaining,
                expression,
                arithmetic,
                statement,
            )?
        };
        self.emit_addressed_update(place, replacement, statement)
    }

    /// Read all replacements from the same tuple before rebuilding the
    /// record. A swap must observe the original values of both fields.
    pub(in super::super) fn replace_fields(
        &mut self,
        mut base: PendingValue,
        names: &[String],
        replacement: PendingValue,
        syntax: &SyntaxNode,
        statement: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        for (ordinal, name) in names.iter().enumerate() {
            let ordinal = self.constant_exact(
                SchemaBody::Index,
                ValueDataDraft::Index((ordinal + 1) as u64),
            );
            let value = self.select_values(replacement, vec![Some(ordinal)], syntax)?;
            let place = AssignmentPlace::field(base, self.field_key(name));
            base = self.emit_addressed_update(place, value, statement)?;
        }
        Ok(base)
    }

    fn conform_assignment_value(
        &mut self,
        replacement: PendingValue,
        mut expected: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        // Maintained matrix assignment broadcasts scalar replacement values.
        if !matches!(
            self.schema_draft_of(replacement)?.body,
            SchemaBody::Matrix { .. }
        ) && let SchemaBody::Matrix { element, .. } = &expected.body
        {
            expected.body = *element.clone();
        }
        self.conform_schema_draft(
            replacement,
            &expected,
            syntax,
            "source-semantics/incompatible-assignment-kind",
            "assignment value does not satisfy the selected binding's schema",
        )
    }

    pub(in super::super) fn document_assignment_selection(
        &mut self,
        base: PendingValue,
        selectors: Vec<Option<PendingValue>>,
        syntax: &SyntaxNode,
        read: bool,
    ) -> Result<(Option<PendingValue>, SchemaDraft, AssignmentPlace), SourceSemanticError> {
        // Validate once through the read-selection authority, but emit a read
        // only when nested or mixed-kind arithmetic actually consumes it.
        // Whole-value writes preserve the destination geometry.
        let mut selection = if matches!(selectors.as_slice(), [None] | [None, None]) {
            PendingSelection {
                operation: None,
                inputs: vec![base],
                schema: self.schema_draft_of(base)?.into(),
            }
        } else {
            self.prepare_selection(base, selectors.clone(), syntax)?
        };
        let selected_schema = selection.schema.clone();
        // Normalize a positive matrix ordinal once, on the prepared inputs.
        // A checked u64 already has the kernel representation. Keep relative
        // selectors, live edges, map keys and tuple ordinals as supplied.
        if matches!(self.schema_draft_of(base)?.body, SchemaBody::Matrix { .. }) {
            for selector in &mut selection.inputs[1..] {
                if matches!(*selector, PendingValue::Constant(_))
                    && self.schema_of(*selector)? != Some(BuiltinSchema::U64)
                    && let Some(index) = self.constant_selection_ordinal(*selector)
                {
                    *selector = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(index));
                }
            }
        }
        let resolved_selectors = selection.inputs[1..].to_vec();
        let selected =
            (read || selection.operation.is_none()).then(|| self.emit_selection(selection, syntax));
        let operation = match selectors.as_slice() {
            [None] | [None, None] => "core/assign/whole-value",
            [Some(_), None] => "core/assign/indexed-rows",
            [None, Some(_)] => "core/assign/indexed-columns",
            [Some(_), Some(_)] => "core/assign/indexed-rectangle",
            [Some(_)] => match self.schema_draft_of(base)?.body {
                SchemaBody::Map { .. } => "core/assign/collection-entry",
                SchemaBody::Tuple(_) => "core/assign/single-element",
                _ => "core/assign/indexed-axis",
            },
            _ => unreachable!("selection validation checks arity"),
        };
        let place = AssignmentPlace {
            base,
            selectors: resolved_selectors,
            operation,
        };
        Ok((selected, selected_schema, place))
    }
}

#[test]
fn field_assignment_reuses_the_projection_selector() {
    use mech_syntax::document::{ParseConfig, TextSnapshot, parse_canonical_document};

    fn assignment(node: SyntaxNode) -> Option<VariableAssignSyntax> {
        VariableAssignSyntax::cast(node.clone()).or_else(|| node.children().find_map(assignment))
    }

    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(1), Revision(1), "row.flag = false").unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean());
    let update = assignment(parsed.syntax()).unwrap();
    let syntax = update.syntax();
    let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(syntax));
    let initial = builder.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
    let base = builder
        .pack_record(vec![("flag".to_owned(), initial)], syntax)
        .unwrap();
    let before = builder.nodes.len();
    let PendingValue::Node(result) = builder
        .document_selected_update(
            base,
            &update.target().unwrap().subscripts().unwrap().items(),
            &update.value().unwrap(),
            None,
            syntax,
        )
        .unwrap()
    else {
        panic!("field update must produce a new version");
    };
    // Inspect the pending edges before constant deduplication can hide
    // a second allocation of the same field ID.
    let read = &builder.nodes[before].inputs;
    let write = &builder.nodes[result as usize].inputs;
    assert!(read[0] == base && write[0] == base);
    assert!(read[1] == write[2]);
}

#[test]
fn matrix_assignment_shares_one_selector_with_its_read() {
    use mech_syntax::document::{ParseConfig, TextSnapshot, parse_canonical_document};

    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(1), Revision(1), "a[1] = true").unwrap(),
        ParseConfig::default(),
    );
    let syntax = parsed.syntax();
    let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(&syntax));
    let matrix = builder.constant_exact(
        SchemaBody::Matrix {
            element: Box::new(SchemaBody::Bool),
            dimensions: vec![DimensionExpr::Constant(1); 2].into_boxed_slice(),
        },
        ValueDataDraft::Matrix(vec![ValueDataDraft::Bool(false)].into_boxed_slice()),
    );
    let cell = builder.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
    let native = builder.constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
    let small = builder.constant(BuiltinSchema::U8, ValueDataDraft::U8(1));
    let relative = builder.constant(BuiltinSchema::I32, ValueDataDraft::I32(-1));
    let live = builder.declare_state("index", small, &syntax).unwrap();
    let map = builder.pack_map(vec![(small, cell)], &syntax).unwrap();
    let tuple = builder.pack_tuple(vec![cell, cell], &syntax).unwrap();

    // Observe the edges before finalization can deduplicate constants.
    for (base, selector, normalize) in [
        (matrix, native, false),
        (matrix, small, true),
        (matrix, relative, false),
        (matrix, live, false),
        (map, small, false),
        (tuple, small, false),
    ] {
        let before = builder.constants.len();
        let (Some(PendingValue::Node(read)), _, place) = builder
            .document_assignment_selection(base, vec![Some(selector)], &syntax, true)
            .unwrap()
        else {
            panic!("expected a selected read");
        };
        let PendingValue::Node(write) =
            builder.emit_addressed_update(place, cell, &syntax).unwrap()
        else {
            panic!("expected an addressed update");
        };
        let edge = builder.nodes[read as usize].inputs[1];
        assert!(edge == builder.nodes[write as usize].inputs[2]);
        if normalize {
            assert_eq!(builder.schema_of(edge).unwrap(), Some(BuiltinSchema::U64));
            assert_eq!(builder.constant_selection_ordinal(edge), Some(1));
        } else {
            assert!(edge == selector);
        }
        assert_eq!(builder.constants.len(), before + usize::from(normalize));
    }
}
