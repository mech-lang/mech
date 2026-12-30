//! Canonical document type declarations. Aliases and enums share one ordered
//! environment so annotations, constructors, functions, and patterns resolve
//! the same nominal identities.

use super::*;

#[derive(Clone)]
enum RawTypeDeclaration {
    Alias {
        annotation: KindAnnotationSyntax,
        syntax: SyntaxNode,
    },
    Enum {
        variants: Vec<(String, Option<KindAnnotationSyntax>, SyntaxNode)>,
        syntax: SyntaxNode,
    },
}

fn collect(
    units: &[DocumentUnit],
    declarations: &mut BTreeMap<String, RawTypeDeclaration>,
    names: &mut Declarations,
    aliases: bool,
) -> Result<(), SourceSemanticError> {
    for unit in units {
        let (name, declaration, syntax) = match unit {
            DocumentUnit::Kind(kind) if aliases => {
                let name = kind.name().ok_or_else(|| {
                    internal(
                        SourceSemanticAnchor::for_node(kind.syntax()),
                        "kind declaration has no name".to_owned(),
                    )
                })?;
                let annotation = kind.annotation().ok_or_else(|| {
                    internal(
                        SourceSemanticAnchor::for_node(kind.syntax()),
                        "kind declaration has no annotation".to_owned(),
                    )
                })?;
                (
                    node_text(name.syntax())?,
                    RawTypeDeclaration::Alias {
                        annotation,
                        syntax: kind.syntax().clone(),
                    },
                    kind.syntax(),
                )
            }
            DocumentUnit::Enum(enumeration) => {
                let name = enumeration.name().ok_or_else(|| {
                    internal(
                        SourceSemanticAnchor::for_node(enumeration.syntax()),
                        "enum declaration has no name".to_owned(),
                    )
                })?;
                let mut names = BTreeSet::new();
                let variants = enumeration
                    .variants()
                    .into_iter()
                    .map(|variant| {
                        let name = variant.name().ok_or_else(|| {
                            internal(
                                SourceSemanticAnchor::for_node(variant.syntax()),
                                "enum variant has no name".to_owned(),
                            )
                        })?;
                        let name = node_text(name.syntax())?;
                        if !names.insert(name.clone()) {
                            return Err(SourceSemanticError {
                                code: "source-semantics/duplicate-enum-variant",
                                message: format!("enum variant {name} is declared more than once"),
                                anchor: SourceSemanticAnchor::for_node(variant.syntax()),
                            });
                        }
                        Ok((name, variant.payload(), variant.syntax().clone()))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                (
                    node_text(name.syntax())?,
                    RawTypeDeclaration::Enum {
                        variants,
                        syntax: enumeration.syntax().clone(),
                    },
                    enumeration.syntax(),
                )
            }
            DocumentUnit::Fence(_, _, nested) => {
                collect(nested, declarations, names, aliases)?;
                continue;
            }
            _ => continue,
        };
        if builtin_kind_named(&name).is_some() || matches!(name.as_str(), "ix" | "index" | "id") {
            return Err(SourceSemanticError {
                code: "source-semantics/builtin-kind-declaration",
                message: format!("kind {name} collides with a builtin kind"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        names.bind(&name, Role::Kind, None, syntax)?;
        declarations.insert(name, declaration);
    }
    Ok(())
}

pub(super) fn enum_declarations(
    units: &[DocumentUnit],
) -> Result<Vec<(String, SyntaxNode)>, SourceSemanticError> {
    let mut declarations = BTreeMap::new();
    // Identifying enum owners must not parse unrelated kind aliases or
    // try to resolve a parameterized declaration without its binders.
    collect(
        units,
        &mut declarations,
        &mut Declarations::default(),
        false,
    )?;
    Ok(declarations
        .into_iter()
        .filter_map(|(name, declaration)| match declaration {
            RawTypeDeclaration::Enum { syntax, .. } => Some((name, syntax)),
            RawTypeDeclaration::Alias { .. } => None,
        })
        .collect())
}

pub(super) fn enum_nominal_key(
    origin: &CanonicalNominalPath,
    name: &str,
) -> Result<NominalKey, mech_core::SemanticModelError> {
    let path = CanonicalNominalPath::new(
        origin
            .segments()
            .iter()
            .cloned()
            .chain([name.to_owned()])
            .collect::<Vec<_>>(),
    )?;
    Ok(NominalKey::from_path(NominalKind::Enum, &path))
}

fn enum_schema(
    name: &str,
    variants: &[(String, Option<KindAnnotationSyntax>, SyntaxNode)],
    syntax: &SyntaxNode,
    nominal_origin: Option<&CanonicalNominalPath>,
    mut resolve: impl FnMut(&KindAnnotationSyntax) -> Result<SchemaDraft, SourceSemanticError>,
) -> Result<SchemaDraft, SourceSemanticError> {
    let origin = nominal_origin.ok_or_else(|| SourceSemanticError {
        code: "source-semantics/nominal-origin-required",
        message: "enum declarations require the defining package and module namespace".to_owned(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    })?;
    let key = enum_nominal_key(origin, name).map_err(|error| {
        internal(
            SourceSemanticAnchor::for_node(syntax),
            format!("invalid enum path: {error:?}"),
        )
    })?;
    let variants = variants
        .iter()
        .map(|(variant, payload, syntax)| {
            let payload = payload
                .as_ref()
                .map(|payload| {
                    let payload = resolve(payload)?;
                    if !payload.dimension_parameters.is_empty() {
                        return Err(SourceSemanticError {
                            code: "source-semantics/enum-payload-requires-closed-kind",
                            message: format!(
                                "enum variant {variant} requires a closed payload kind"
                            ),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        });
                    }
                    Ok(payload.body)
                })
                .transpose()?;
            Ok(mech_core::EnumVariantSchema {
                name: variant.clone(),
                payload,
            })
        })
        .collect::<Result<Vec<_>, SourceSemanticError>>()?;
    Ok(SchemaDraft {
        body: SchemaBody::Enum {
            key,
            variants: variants.into_boxed_slice(),
        },
        dimension_parameters: Box::new([]),
    })
}

impl SemanticBuilder {
    pub(super) fn register_document_types(
        &mut self,
        units: &[DocumentUnit],
        nominal_origin: Option<&CanonicalNominalPath>,
    ) -> Result<(), SourceSemanticError> {
        self.types.register(
            units,
            nominal_origin,
            &mut self.declaration_schemas,
            &mut Declarations::default(),
        )?;
        self.document_function_plans.clear();
        Ok(())
    }
}

impl DocumentTypes {
    pub(super) fn register(
        &mut self,
        units: &[DocumentUnit],
        nominal_origin: Option<&CanonicalNominalPath>,
        declarations: &mut Vec<PendingNominalDeclaration>,
        names: &mut Declarations,
    ) -> Result<(), SourceSemanticError> {
        let mut raw = BTreeMap::new();
        collect(units, &mut raw, names, true)?;
        let mut pending = raw.keys().cloned().collect::<BTreeSet<_>>();
        let mut resolved = std::mem::take(&mut self.kinds);
        for (name, declaration) in &raw {
            if resolved.contains_key(name) {
                let (RawTypeDeclaration::Alias { syntax, .. }
                | RawTypeDeclaration::Enum { syntax, .. }) = declaration;
                return Err(SourceSemanticError {
                    code: "source-semantics/duplicate-kind-declaration",
                    message: format!("kind {name} conflicts with an imported kind"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        while !pending.is_empty() {
            let mut progressed = false;
            for name in pending.iter().cloned().collect::<Vec<_>>() {
                let result = match &raw[&name] {
                    RawTypeDeclaration::Alias { annotation, .. } => {
                        annotation_schema_draft_with_declarations(annotation, &resolved, &pending)
                    }
                    RawTypeDeclaration::Enum { variants, syntax } => {
                        enum_schema(&name, variants, syntax, nominal_origin, |payload| {
                            annotation_schema_draft_with_declarations(payload, &resolved, &pending)
                        })
                    }
                };
                match result {
                    Ok(schema) => {
                        let syntax = match &raw[&name] {
                            RawTypeDeclaration::Alias { syntax, .. }
                            | RawTypeDeclaration::Enum { syntax, .. } => syntax,
                        };
                        schema.finalize_ref().map_err(|error| SourceSemanticError {
                            code: "source-semantics/invalid-kind-declaration",
                            message: format!("kind {name} is invalid: {error:?}"),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        })?;
                        pending.remove(&name);
                        resolved.insert(name, schema);
                        progressed = true;
                    }
                    Err(error) if error.code == "source-semantics/pending-kind-declaration" => {}
                    Err(error) => return Err(error),
                }
            }
            if !progressed {
                let name = pending.iter().next().unwrap();
                let syntax = match &raw[name] {
                    RawTypeDeclaration::Alias { syntax, .. }
                    | RawTypeDeclaration::Enum { syntax, .. } => syntax,
                };
                return Err(SourceSemanticError {
                    code: "source-semantics/cyclic-kind-declaration",
                    message: format!("kind {name} participates in a declaration cycle"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        self.kinds = resolved;
        for (name, declaration) in &raw {
            if let RawTypeDeclaration::Enum { syntax, .. } = declaration {
                self.register_enum(name, syntax, declarations)?;
            }
        }
        Ok(())
    }

    fn register_enum(
        &mut self,
        name: &str,
        syntax: &SyntaxNode,
        declarations: &mut Vec<PendingNominalDeclaration>,
    ) -> Result<(), SourceSemanticError> {
        let schema = self.kinds[name].clone();
        declarations.push(PendingNominalDeclaration {
            document_id: SourceSemanticAnchor::for_node(syntax).document.0,
            relative_path: vec![name.to_owned()].into_boxed_slice(),
            schema: schema.clone(),
        });
        let SchemaBody::Enum { variants, .. } = &schema.body else {
            unreachable!("resolved enum schema")
        };
        for (ordinal, variant) in variants.iter().enumerate() {
            self.variants
                .entry(variant.name.clone())
                .or_default()
                .push(DeclaredEnumVariant {
                    schema: schema.clone(),
                    ordinal: u32::try_from(ordinal).map_err(|_| SourceSemanticError {
                        code: "source-semantics/enum-variant-identity-exhausted",
                        message: format!("enum {name} has too many variants"),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    })?,
                    payload: variant.payload.clone(),
                });
        }
        Ok(())
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) struct PendingEnums<'a> {
    raw: BTreeMap<String, RawTypeDeclaration>,
    origin: Option<&'a CanonicalNominalPath>,
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
impl<'a> PendingEnums<'a> {
    pub(super) fn collect(
        units: &[DocumentUnit],
        origin: Option<&'a CanonicalNominalPath>,
        names: &mut Declarations,
    ) -> Result<Self, SourceSemanticError> {
        let mut raw = BTreeMap::new();
        collect(units, &mut raw, names, false)?;
        Ok(Self { raw, origin })
    }

    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.raw.keys().map(String::as_str)
    }

    pub(crate) fn len(&self) -> usize {
        self.raw.len()
    }

    pub(crate) fn resolve(
        &mut self,
        types: &mut DocumentTypes,
        declarations: &mut Vec<PendingNominalDeclaration>,
        kinds: &mut crate::draft16::Kinds,
        diagnostics: &mut Vec<crate::draft16::CheckError>,
    ) -> crate::draft16::CheckResult<()> {
        use crate::draft16::CheckError;
        for (name, declaration) in std::mem::take(&mut self.raw) {
            let RawTypeDeclaration::Enum { variants, syntax } = &declaration else {
                unreachable!("enum declaration expected")
            };
            let result = enum_schema(&name, variants, syntax, self.origin, |annotation| {
                annotation_schema_draft_with_declarations(
                    annotation,
                    &types.kinds,
                    &BTreeSet::new(),
                )
            });
            match result {
                Ok(schema) => {
                    schema.finalize_ref().map_err(|e| {
                        CheckError::new(
                            "source-semantics/invalid-kind-declaration",
                            format!("{name}: {e:?}"),
                        )
                        .at(syntax)
                    })?;
                    kinds.insert(&name, crate::draft16::Kind::tag_kind(&schema.body).unwrap())?;
                    types.kinds.insert(name.clone(), schema);
                    types.register_enum(&name, syntax, declarations)?;
                }
                Err(error) => {
                    diagnostics.push(error.into());
                    self.raw.insert(name, declaration);
                }
            }
        }
        Ok(())
    }
}
