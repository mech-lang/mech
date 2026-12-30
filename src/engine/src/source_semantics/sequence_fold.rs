//! An ordered fold expands to a lexical loop with one statically bound step.
use super::*;

const FOLD: &str = "sequence/fold";
pub(crate) const PARAMETERS: [&str; 3] = ["values", "seed", "step"];

impl SemanticBuilder {
    pub(super) fn is_sequence_fold(&self, name: &str) -> bool {
        name == FOLD
            || (name == "fold"
                && self
                    .function_environment
                    .as_ref()
                    .and_then(|env| env.resolve_name(name))
                    .is_none())
    }

    /// A standalone expression has no lexical function declarations.
    /// Validate the argument labels before reporting the missing step.
    pub(super) fn unbound_fold_step(
        receiver: Option<PendingValue>,
        values: &[ExpressionSyntax],
        names: &[String],
        syntax: &SyntaxNode,
    ) -> SourceSemanticError {
        let order = match crate::source_semantics::ArgumentOrder::resolve(
            FOLD,
            PARAMETERS.into_iter().map(Some),
            names,
        ) {
            Ok(order) => order,
            Err((code, message)) => {
                return SourceSemanticError {
                    code,
                    message,
                    anchor: SourceSemanticAnchor::for_node(syntax),
                };
            }
        };
        let step = values
            .iter()
            .enumerate()
            .find(|(i, _)| order.parameter(*i + usize::from(receiver.is_some())) == 2);
        SourceSemanticError {
            code: "source-semantics/expected-named-function",
            message: "a function argument requires a named Mech function".into(),
            anchor: SourceSemanticAnchor::for_node(step.map_or(syntax, |(_, e)| e.syntax())),
        }
    }

    /// Carry the previous result and a one-based ordinal through the same
    /// lexical loop for sequence/fold and checked addressed updates. The
    /// sequence and all captures have been evaluated before loop entry.
    pub(super) fn ordered_fold(
        &mut self,
        sequence: PendingValue,
        seed: PendingValue,
        accumulator: &SchemaDraft,
        syntax: &SyntaxNode,
        advance: impl FnOnce(
            &mut Self,
            PendingValue,
            PendingValue,
        ) -> Result<PendingValue, SourceSemanticError>,
    ) -> Result<PendingValue, SourceSemanticError> {
        if self.control_depth >= crate::MAX_CONTROL_DEPTH {
            return Err(SourceSemanticError {
                code: "source-semantics/control-depth-limit",
                message: "fold exceeds the lexical control depth".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let anchor = SourceSemanticAnchor::for_node(syntax);
        let index_kind = builtin_schema_draft(BuiltinSchema::U64);
        let carrier =
            function_argument_shape::tuple([accumulator.clone(), index_kind.clone()], anchor)?;
        let one = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
        let length = self.emit_fold_operation("sequence/length", vec![sequence], syntax)?;
        let initial = self.emit_with_schema_draft(
            "core/composite-pack",
            vec![seed, one],
            carrier.clone(),
            syntax,
            "fold-carrier",
            None,
        );

        let scope_start = self.nodes.len();
        let mut fields = Vec::new();
        let mut bindings = BTreeMap::new();
        let [state, index] = [accumulator.clone(), index_kind].map(|schema| {
            let slot = self.nodes.len() as u32;
            let local = fields.len() as u32;
            self.nodes.push(PendingNode {
                body: PendingNodeBody::CollectionBinding,
                inferable_projection: false,
                inputs: Vec::new(),
                schema: schema.clone().into(),
                exposes_output: true,
                state: None,
                semantic: SourceSemanticNode {
                    operation: String::new(),
                    role: "fold-binding",
                    detail: None,
                    anchor,
                },
            });
            bindings.insert(slot, local);
            fields.push(crate::CollectionPattern::Bind { local, schema });
            PendingValue::Node(slot)
        });
        let pattern = crate::MatchPattern::Structural(crate::CollectionPattern::Tuple(
            fields.into_boxed_slice(),
        ));
        let mut inputs = vec![initial];
        let mut captures = Vec::new();
        let saved_next = self.begin_control_tree();
        self.match_depth += 1;
        let arms = (|| {
            let (guard, _) = self.control_block_with(
                syntax,
                &pattern,
                &bindings,
                initial,
                &mut inputs,
                &mut captures,
                |builder| builder.emit_fold_operation("compare/lte", vec![index, length], syntax),
            )?;
            let (advance, _) = self.control_block_with(
                syntax,
                &pattern,
                &bindings,
                initial,
                &mut inputs,
                &mut captures,
                |builder| {
                    let next = advance(builder, state, index)?;
                    let next = builder.conform_schema_draft(
                        next,
                        accumulator,
                        syntax,
                        "source-semantics/incompatible-fold-step",
                        "fold step must return the accumulator kind",
                    )?;
                    let index =
                        builder.emit_fold_operation("math/add", vec![index, one], syntax)?;
                    let arguments = builder.emit_with_schema_draft(
                        "core/composite-pack",
                        vec![next, index],
                        carrier,
                        syntax,
                        "fold-carrier",
                        None,
                    );
                    let node = builder.nodes.len() as u32;
                    builder.nodes.push(PendingNode {
                        body: PendingNodeBody::RecursiveCall(0),
                        inferable_projection: false,
                        inputs: vec![arguments],
                        schema: accumulator.clone().into(),
                        exposes_output: true,
                        state: None,
                        semantic: SourceSemanticNode {
                            operation: "sequence/fold/recur".to_owned(),
                            role: "recursive-call",
                            detail: None,
                            anchor,
                        },
                    });
                    Ok(PendingValue::Node(node))
                },
            )?;
            let (done, _) = self.control_block_with(
                syntax,
                &pattern,
                &bindings,
                initial,
                &mut inputs,
                &mut captures,
                |_| Ok(state),
            )?;
            Ok(vec![
                PendingMatchArm {
                    pattern: pattern.clone(),
                    guard: Some(guard),
                    body: advance,
                },
                PendingMatchArm {
                    pattern,
                    guard: None,
                    body: done,
                },
            ])
        })();
        self.match_depth -= 1;
        self.nodes.truncate(scope_start);
        if self.control_depth == 0 {
            self.next_control_block = saved_next;
        }
        let arms = arms?;
        let result = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Match(PendingMatch {
                partial: false,
                captures,
                arms,
            }),
            inferable_projection: false,
            inputs,
            schema: accumulator.clone().into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: "match".to_owned(),
                role: "sequence-fold",
                detail: None,
                anchor,
            },
        });
        Ok(PendingValue::Node(result))
    }

    fn emit_fold_operation(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (inputs, output) = self
            .resolve_maintained_call(name, inputs, syntax)?
            .ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    format!("fold operation {name} is unavailable"),
                )
            })?;
        Ok(self.emit_with_schema_draft(name, inputs, output, syntax, "fold", None))
    }
}
