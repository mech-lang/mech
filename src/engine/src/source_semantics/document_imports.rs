//! Resolve typed module declarations against the configured function catalog.
use super::*;
use mech_syntax::document::{CanonicalModuleImportBodySyntax, ModuleImportSyntax};

impl SemanticBuilder {
    pub(super) fn register_document_imports(
        &mut self,
        units: &[DocumentUnit],
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        for unit in units {
            match unit {
                DocumentUnit::Import(import) => {
                    self.register_module_import(import, resolved_source_modules)?
                }
                DocumentUnit::Fence(_, _, units) => {
                    self.register_document_imports(units, resolved_source_modules)?
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn register_module_import(
        &mut self,
        import: &ModuleImportSyntax,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        let syntax = import.syntax();
        let body = self.required(import.body(), syntax, "a module import body")?;
        #[cfg(feature = "dynamic-modules")]
        {
            // Resolve ABI imports at the shared canonical import boundary,
            // before namespace/glob exports are enumerated. Source modules and
            // context imports retain their resolver-owned authority.
            let context_import = matches!(&body,
                CanonicalModuleImportBodySyntax::AliasedItem(body)
                    if body.alias().is_some_and(|alias| alias.context().is_some()));
            if !context_import {
                let module = match &body {
                    CanonicalModuleImportBodySyntax::Module(body) => body.module(),
                    CanonicalModuleImportBodySyntax::AliasedItem(body) => body.module(),
                    CanonicalModuleImportBodySyntax::Suffix(body) => body.module(),
                };
                let module = node_text(self.required(module, syntax, "a module name")?.syntax())?;
                if !resolved_source_modules.contains(&module)
                    && let Some(catalog) = self.function_catalog.as_ref()
                    && !catalog.has_module(&module)
                {
                    let mut builder = mech_core::FunctionCatalogBuilder::from_catalog(catalog);
                    crate::install_dynamic_source_module(&mut builder, &module).map_err(
                        |error| SourceSemanticError {
                            code: "source-semantics/unknown-function-import",
                            message: error.display_message(),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        },
                    )?;
                    self.function_catalog = Some(Arc::new(builder.build().map_err(|error| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            error.display_message(),
                        )
                    })?));
                }
            }
        }
        let (module, items) = match body {
            CanonicalModuleImportBodySyntax::Module(body) => {
                let module = self.required(body.module(), syntax, "a module name")?;
                let module = node_text(module.syntax())?;
                let items =
                    self.function_catalog
                        .as_ref()
                        .map(|catalog| {
                            catalog
                                .module_exports(&module)
                                .filter_map(|export| {
                                    export.item.as_ref().map(|item| {
                                        (item.clone(), Some(format!("{module}/{item}")))
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                (module, items)
            }
            CanonicalModuleImportBodySyntax::AliasedItem(body) => {
                let alias = self.required(body.alias(), syntax, "a module item alias")?;
                if alias.context().is_some() {
                    return Ok(());
                }
                let alias = self.required(
                    alias.value().and_then(|alias| alias.path()),
                    syntax,
                    "a value alias",
                )?;
                let module = self.required(body.module(), syntax, "a module name")?;
                let item = self.required(body.item(), syntax, "a module item")?;
                (
                    node_text(module.syntax())?,
                    vec![(node_text(item.syntax())?, Some(node_text(alias.syntax())?))],
                )
            }
            CanonicalModuleImportBodySyntax::Suffix(body) => {
                let module = node_text(
                    self.required(body.module(), syntax, "a module name")?
                        .syntax(),
                )?;
                if body.is_glob() {
                    let items = self
                        .function_catalog
                        .as_ref()
                        .map(|catalog| {
                            catalog
                                .module_exports(&module)
                                .filter_map(|export| {
                                    export.item.as_ref().map(|item| (item.clone(), None))
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    (module, items)
                } else if let Some(group) = body.group() {
                    let items = group
                        .items()
                        .map(|item| {
                            let path = self.required(item.path(), syntax, "a module item")?;
                            Ok((node_text(path.syntax())?, None))
                        })
                        .collect::<Result<_, SourceSemanticError>>()?;
                    (module, items)
                } else {
                    let item = self.required(body.item(), syntax, "a module item")?;
                    (module, vec![(node_text(item.syntax())?, None)])
                }
            }
        };
        if resolved_source_modules.contains(&module) {
            return Ok(());
        }
        let Some(catalog) = self.function_catalog.as_ref() else {
            return Ok(());
        };
        // Source-module value exports are bound by the resolver. Only catalog
        // modules contribute function names at this boundary.
        if !catalog.has_module(&module) {
            return Err(SourceSemanticError {
                code: "source-semantics/unknown-function-import",
                message: format!(
                    "module {module} is not available in the configured catalog or resolved source modules"
                ),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let imports_sort_order = matches!(module.as_str(), "table" | "sequence")
            && items.iter().any(|(item, _)| item == "sort-indices");
        for (item, alias) in items {
            let export =
                catalog
                    .module_export(&module, &item)
                    .ok_or_else(|| SourceSemanticError {
                        code: "source-semantics/unknown-function-import",
                        message: format!("module {module} has no function {item}"),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    })?;
            let name = alias.unwrap_or_else(|| item.rsplit('/').next().unwrap_or(&item).to_owned());
            let document_callable = self.has_document_callable(&name);
            let environment = self
                .function_environment
                .as_mut()
                .expect("a configured catalog has a function environment");
            if (self.function_imports.contains(&name)
                && environment.resolve_name(&name)
                    != Some(crate::FunctionBinding::CatalogOperation(export.operation)))
                || document_callable
            {
                return Err(SourceSemanticError {
                    code: "source-semantics/conflicting-function-import",
                    message: format!("function import {name} conflicts with another declaration"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            environment
                .bind_catalog_export(export, &name)
                .map_err(|error| SourceSemanticError {
                    code: "source-semantics/invalid-function-import",
                    message: error.display_message(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                })?;
            self.function_imports.insert(name);
        }
        if imports_sort_order && !self.declared_kinds.contains_key("sequence/sort-order") {
            let schema = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: mech_core::sort_order_schema(),
            };
            if let SchemaBody::Enum { variants, .. } = &schema.body {
                for (ordinal, variant) in variants.iter().enumerate() {
                    self.declared_variants
                        .entry(variant.name.clone())
                        .or_default()
                        .push(DeclaredEnumVariant {
                            schema: schema.clone(),
                            ordinal: ordinal as u32,
                            payload: None,
                        });
                }
            }
            self.declared_kinds
                .insert("table/sort-order".into(), schema.clone());
            self.declared_kinds
                .insert("sequence/sort-order".into(), schema);
        }
        Ok(())
    }
}
