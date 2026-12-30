//! Typed receiver suffixes share the source catalog and ordinary call lowering.
use super::*;

const SEQUENCE_LENGTH: &str = "sequence/length";

pub(crate) struct SelectedReceiverMember {
    pub(crate) canonical_name: String,
    pub(crate) unary: Option<(
        mech_core::ResolvedOverload,
        ResolvedOutputSchemaRule,
        OperationContractDeclaration,
    )>,
}

impl SelectedReceiverMember {
    pub(crate) fn unary_result(&self) -> Option<&KindExpr> {
        Some(self.unary.as_ref()?.0.outputs.first()?.kind())
    }
}

impl crate::FunctionEnvironment {
    /// Select the exported operation once. Explicit suffix arguments still
    /// require full overload resolution after checking the receiver prefix.
    pub(crate) fn select_source_member(
        &self,
        catalog: &mech_core::FunctionCatalog,
        receiver: Option<&ResolvedType>,
        name: &str,
        syntax: &SyntaxNode,
        call_arity: Option<usize>,
        scope: crate::ReceiverMemberQuery<'_>,
        allow_length: bool,
    ) -> Result<(String, SelectedReceiverMember), SourceSemanticError> {
        use crate::{ReceiverMemberCompatibility as Compatibility, ReceiverMemberRole as Role};
        let mut selections = BTreeMap::new();
        let mut candidates = BTreeSet::new();
        let mut unresolved = false;
        let mut wrong_arity = BTreeSet::new();
        for member in self.receiver_members(
            catalog,
            receiver,
            crate::ReceiverMemberQuery {
                role: if call_arity.is_some() {
                    Role::Completion
                } else {
                    Role::UnaryPureProjection
                },
                exact_name: Some(name),
                include_unavailable: true,
                ..scope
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
            let unary = match member.compatibility {
                Compatibility::Available {
                    resolution,
                    rule,
                    contract,
                } => Some((resolution, rule, contract)),
                Compatibility::PrefixCompatible { .. } | Compatibility::ArgumentsRequired
                    if call_arity.is_some() =>
                {
                    None
                }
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
            selections.insert(member.canonical_name, (member.visible_names, unary));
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
        if let Some((canonical_name, (visible_names, unary))) = selections.into_iter().next() {
            let local = visible_names.into_vec().into_iter().next().ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "missing receiver binding".into(),
                )
            })?;
            return Ok((
                local,
                SelectedReceiverMember {
                    canonical_name,
                    unary,
                },
            ));
        }
        // Sequence length is a built-in projection for String and matrix receivers.
        if name == "length"
            && call_arity.is_none_or(|arity| arity == 1)
            && allow_length
            && catalog.source_type_declaration(SEQUENCE_LENGTH).is_some()
        {
            return Ok((
                SEQUENCE_LENGTH.to_owned(),
                SelectedReceiverMember {
                    canonical_name: SEQUENCE_LENGTH.to_owned(),
                    unary: None,
                },
            ));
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
