//! Typed receiver suffixes share the source catalog and ordinary call lowering.
use super::*;

const SEQUENCE_LENGTH: &str = "sequence/length";

pub(super) struct SelectedReceiverMember {
    canonical_name: String,
    declaration: mech_core::FunctionTypeDeclaration,
    pub(super) unary_result: Option<KindExpr>,
}

impl SemanticBuilder {
    pub(super) fn receiver_member(
        &mut self,
        receiver: PendingValue,
        member: &ReceiverMemberSyntax,
    ) -> Result<PendingValue, SourceSemanticError> {
        let syntax = member.syntax();
        let name = self.required(member.name(), syntax, "a receiver member name")?;
        let name = node_text(name.syntax())?;
        let arguments = member.arguments();
        let arity = arguments.as_ref().map(|args| args.arguments().len() + 1);
        let schema = self.schema_draft_of(receiver)?;
        let selection = self.select_receiver_member(&schema, &name, syntax, arity)?;
        self.invoke_source_call(
            &name,
            Some((selection.canonical_name, selection.declaration)),
            Some(receiver),
            arguments.as_ref(),
            syntax,
            None,
        )
    }

    pub(super) fn select_receiver_member(
        &self,
        schema: &SchemaDraft,
        name: &str,
        syntax: &SyntaxNode,
        call_arity: Option<usize>,
    ) -> Result<SelectedReceiverMember, SourceSemanticError> {
        use crate::{ReceiverMemberCompatibility as Compatibility, ReceiverMemberRole as Role};
        let (Some(catalog), Some(environment)) = (
            self.function_catalog.as_ref(),
            self.function_environment.as_ref(),
        ) else {
            return Err(SourceSemanticError {
                code: "source-semantics/unavailable-underscore-address",
                message: format!("member {name} requires a source catalog"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        };
        let excluded = self
            .resolved_source_modules
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let excluded_names = self
            .local_functions
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let receiver = if matches!(schema.body, SchemaBody::Dynamic) {
            None
        } else {
            Some(
                ResolvedType::from_schema_body(&schema.body, &schema.dimension_parameters)
                    .map_err(|error| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            format!("invalid receiver kind: {error}"),
                        )
                    })?,
            )
        };
        let mut selections = BTreeMap::new();
        let mut candidates = BTreeSet::new();
        let mut unresolved = false;
        let mut wrong_arity = BTreeSet::new();
        for member in environment.receiver_members(
            catalog,
            receiver.as_ref(),
            crate::ReceiverMemberQuery {
                role: if call_arity.is_some() {
                    Role::Completion
                } else {
                    Role::UnaryPureProjection
                },
                exact_name: Some(name),
                excluded_module_roots: &excluded,
                excluded_names: &excluded_names,
                include_unavailable: true,
            },
        ) {
            if let Some(arity) = call_arity
                && !member
                    .contracts
                    .iter()
                    .any(|contract| contract.inputs.accepts_arity(arity))
            {
                if matches!(
                    member.compatibility,
                    Compatibility::Available { .. }
                        | Compatibility::PrefixCompatible { .. }
                        | Compatibility::ArgumentsRequired
                ) {
                    wrong_arity.insert(member.canonical_name);
                }
                continue;
            }
            candidates.insert(member.canonical_name.clone());
            let unary_result = match member.compatibility {
                Compatibility::Available { resolution, .. } => {
                    resolution.outputs.first().map(|output| output.kind().clone())
                }
                Compatibility::PrefixCompatible { .. } | Compatibility::ArgumentsRequired
                    if call_arity.is_some() => None,
                Compatibility::UnresolvedReceiver => {
                    unresolved = true;
                    continue;
                }
                Compatibility::Ambiguous(error) => {
                    return Err(SourceSemanticError {
                        code: "source-semantics/ambiguous-underscore-address",
                        message: format!(
                            "{} has ambiguous receiver overloads: {error}",
                            member.canonical_name
                        ),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
                _ => continue,
            };
            selections.insert(member.canonical_name, (member.declaration, unary_result));
        }
        if selections.len() > 1 {
            let names = selections.keys().cloned().collect::<Vec<_>>().join(", ");
            return Err(SourceSemanticError {
                code: "source-semantics/ambiguous-underscore-address",
                message: format!(
                    "member {name} has multiple type-compatible receiver operations: {names}; use an explicit qualified call"
                ),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        if let Some((canonical_name, (declaration, unary_result))) = selections.into_iter().next() {
            return Ok(SelectedReceiverMember {
                canonical_name,
                declaration,
                unary_result,
            });
        }
        // Sequence length is a built-in projection for String and matrix receivers.
        if name == "length"
            && call_arity.is_none_or(|arity| arity == 1)
            && matches!(&schema.body, SchemaBody::String | SchemaBody::Matrix { .. })
            && let Some(declaration) = catalog.source_type_declaration(SEQUENCE_LENGTH)
        {
            return Ok(SelectedReceiverMember {
                canonical_name: SEQUENCE_LENGTH.to_owned(),
                declaration: declaration.clone(),
                unary_result: Some(BuiltinScalarKind::U64.kind_expr()),
            });
        }
        if candidates.is_empty()
            && let Some(arity) = call_arity
            && !wrong_arity.is_empty()
        {
            return Err(SourceSemanticError {
                code: "source-semantics/receiver-call-arity",
                message: format!(
                    "member {name} cannot take {} explicit arguments; check {}",
                    arity - 1,
                    wrong_arity.into_iter().collect::<Vec<_>>().join(", ")
                ),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        Err(SourceSemanticError {
            code: if unresolved {
                "source-semantics/unresolved-underscore-address"
            } else {
                "source-semantics/unavailable-underscore-address"
            },
            message: if candidates.is_empty() {
                format!("no visible operation named {name} for this receiver")
            } else {
                format!(
                    "member {name} has no visible operation for its receiver kind; candidates: {}; import the intended module and give its receiver a concrete kind, or use an explicit qualified call",
                    candidates.into_iter().collect::<Vec<_>>().join(", ")
                )
            },
            anchor: SourceSemanticAnchor::for_node(syntax),
        })
    }
}
