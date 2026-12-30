//! Typed receiver suffixes share the source catalog and ordinary call lowering.
use super::*;

const SEQUENCE_LENGTH: &str = "sequence/length";

pub(crate) struct SelectedReceiverMember {
    pub(crate) canonical_name: String,
    declaration: mech_core::FunctionTypeDeclaration,
    pub(crate) unary: Option<(
        mech_core::ResolvedOverload,
        ResolvedOutputSchemaRule,
        OperationContractDeclaration,
    )>,
}

impl SelectedReceiverMember {
    pub(super) fn unary_result(&self) -> Option<&KindExpr> {
        Some(self.unary.as_ref()?.0.outputs.first()?.kind())
    }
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
        let selection = match self.select_receiver_member(&schema, &name, syntax, arity) {
            Ok(selection) => selection,
            Err(error) if error.code == "source-semantics/unavailable-underscore-address" => {
                // A source function can take the receiver as its first argument.
                // Namespaces expose it by leaf name after the receiver kind matches.
                let schema = schema.into_owned();
                let arity = arity.unwrap_or(1);
                if self.has_document_callable(&name)
                    && self.document_receiver_matches(&name, &schema, arity, syntax)?
                {
                    return self.invoke_source_call(
                        &name,
                        None,
                        Some(receiver),
                        arguments.as_ref(),
                        syntax,
                        None,
                    );
                }
                let candidates = self
                    .linked_source_functions
                    .keys()
                    .filter(|key| key.rsplit_once('/').is_some_and(|(_, leaf)| leaf == name))
                    .cloned()
                    .collect::<Vec<_>>();
                let mut matches = Vec::<String>::new();
                for candidate in candidates {
                    let function = &self.linked_source_functions[&candidate];
                    let already_visible = matches.iter().any(|name| {
                        let prior = &self.linked_source_functions[name];
                        function.has_same_definition(prior)
                    });
                    if already_visible {
                        continue;
                    }
                    if self.document_receiver_matches(&candidate, &schema, arity, syntax)? {
                        matches.push(candidate);
                    }
                }
                match matches.as_slice() {
                    [selected] => {
                        return self.invoke_source_call(
                            selected,
                            None,
                            Some(receiver),
                            arguments.as_ref(),
                            syntax,
                            None,
                        );
                    }
                    [] if name == "replace" && matches!(schema.body, SchemaBody::Map { .. }) => {
                        return self.invoke_source_call(
                            "map/replace", None, Some(receiver), arguments.as_ref(), syntax, None,
                        );
                    }
                    [] if name == "enumerate" && arguments.is_some() => {
                        return self.invoke_source_call(
                            "sequence/enumerate", None, Some(receiver), arguments.as_ref(), syntax, None,
                        );
                    }
                    [] if name == "fold" && arguments.is_some() => {
                        return self.invoke_source_call(
                            "sequence/fold", None, Some(receiver), arguments.as_ref(), syntax, None,
                        );
                    }
                    [] => return Err(error),
                    _ => {
                        return Err(SourceSemanticError {
                            code: "source-semantics/ambiguous-underscore-address",
                            message: format!(
                                "member {name} has multiple matching source functions: {}; use a qualified call",
                                matches.join(", ")
                            ),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        });
                    }
                }
            }
            Err(error) => return Err(error),
        };
        if let Some((resolved, rule, contract)) = selection.unary {
            let [conversion] = resolved.conversions.as_ref() else {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "missing unary receiver conversion".into(),
                ));
            };
            let input = if conversion.source == conversion.target {
                receiver
            } else {
                self.apply_resolved_conversion(receiver, conversion, None, syntax)?
            };
            let canonical = &selection.canonical_name;
            return self.emit_resolved_catalog_call(
                canonical,
                vec![input],
                &selection.declaration,
                &resolved,
                &rule,
                &contract,
                syntax,
                Some(format!("{canonical}()")),
            );
        }
        self.invoke_source_call(
            &name,
            Some(DeclaredSourceCall::Export(
                selection.canonical_name,
                selection.declaration,
            )),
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
        environment
            .select_source_member(
                catalog,
                receiver.as_ref(),
                name,
                syntax,
                call_arity,
                crate::ReceiverMemberQuery {
                    excluded_module_roots: &excluded,
                    excluded_names: &excluded_names,
                    ..Default::default()
                },
                matches!(&schema.body, SchemaBody::String | SchemaBody::Matrix { .. }),
            )
            .map(|(_, selection)| selection)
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
            selections.insert(
                member.canonical_name,
                (member.visible_names, member.declaration, unary),
            );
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
        if let Some((canonical_name, (visible_names, declaration, unary))) =
            selections.into_iter().next()
        {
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
                    declaration,
                    unary,
                },
            ));
        }
        // Sequence length is a built-in projection for String and matrix receivers.
        if name == "length"
            && call_arity.is_none_or(|arity| arity == 1)
            && allow_length
            && let Some(declaration) = catalog.source_type_declaration(SEQUENCE_LENGTH)
        {
            return Ok((
                SEQUENCE_LENGTH.to_owned(),
                SelectedReceiverMember {
                    canonical_name: SEQUENCE_LENGTH.to_owned(),
                    declaration: declaration.clone(),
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
