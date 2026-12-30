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
    let (_, place) = builder.addressed_field(base, "flag", syntax).unwrap();
    let replacement = builder.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
    let PendingValue::Node(result) = builder
        .emit_addressed_update(place, replacement, syntax)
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
