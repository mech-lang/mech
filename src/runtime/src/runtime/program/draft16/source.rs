//! Resolve source modules by the same referrer rules as the resident loader.
//! Dependencies are checked first and their bodies never enter the importer.
use super::*;
use crate::{ResidentDurabilityPolicy, ResolvedSource, SourceRequest};
use mech_core::MechSourceCode;
use mech_engine::draft16::{Interface, Module};
use mech_syntax::draft16::{Body, Expr, Form, Statement, identifier, parse};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn imports(statements: &[Statement]) -> impl Iterator<Item = &str> {
    statements.iter().filter_map(|s| {
        let Form::Import { alias, selector } = &s.form else {
            return None;
        };
        if alias.as_ref().is_some_and(|a| a.starts_with('@')) {
            return None;
        }
        let name = selector.split('/').next()?;
        (!matches!(name, "map" | "sequence" | "set")).then_some(name)
    })
}

/// Distinguish the operations whose typed storage and execution still
/// require a resident artifact, e.g. externally driven observations, document
/// state migration, catalog calls, enums and relative source imports.
fn document_only(statements: &[Statement], catalog: &mech_core::FunctionCatalog) -> bool {
    statements.iter().any(|s|match &s.form {
        Form::Import{selector,alias}=>{
            if alias.as_deref().is_some_and(|a|a.starts_with('@')){
                !matches!(selector.as_str(),"cli/args"|"cli/env"|"cli/stdout"|"cli/stderr")
            }else{
                let name=selector.split('/').next().unwrap_or_default();
                selector.starts_with('.') || selector.contains("://") || selector.ends_with(".mec")
                    || (!matches!(name,"map"|"sequence"|"set") && catalog.has_module(name))
            }
        },
        Form::Context{provider,view,..}=> !provider.starts_with('@') && !provider.starts_with("cli://") && !view.contains('<'),
        Form::Kind{value,..}=> value.starts_with(':'),
        Form::Define{name,..}=>name.ends_with('!'),
        Form::Function(f)=>matches!(&f.body,Body::Match(arms) if arms.iter().any(|arm|arm.patterns.iter().any(|p|matches!(p,Some(Expr::Name(n)) if n!="*")))),
        Form::Handler{event,..}=>statements.iter().any(|s|matches!(&s.form, Form::Define{name,..} if name==event)),
        _=>false
    })
}

// Unannotated document bindings and projections use the artifact's persistent
// identity and publication machinery. The common scalar subset can be
// checked before artifact compilation without resolving any host inputs.
fn plain_scalar(expr: &Expr) -> bool {
    match expr {
        Expr::Bool(_) | Expr::Text(_) | Expr::Number(_, None) => true,
        Expr::Name(name) => !name.starts_with('@'),
        Expr::Negate(x) => plain_scalar(x),
        Expr::Binary(a, op, b) => {
            matches!(
                op.as_str(),
                "+" | "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=" | "==" | "!="
            ) && plain_scalar(a)
                && plain_scalar(b)
        }
        _ => false,
    }
}
fn common_scalar(statements: &[Statement]) -> bool {
    statements.iter().all(|s| match &s.form {
        Form::Define {
            annotation: None,
            value,
            ..
        }
        | Form::Evaluate(value) => plain_scalar(value),
        Form::Update { target, value, .. } => plain_scalar(target) && plain_scalar(value),
        _ => false,
    })
}

fn typed_value(v: &Expr) -> bool {
    match v {
        Expr::Number(_, Some(_))
        | Expr::Project(..)
        | Expr::Kind(_)
        | Expr::Lambda(..)
        | Expr::Pipe { .. } => true,
        Expr::Binary(a, _, b) | Expr::Index(a, b) => typed_value(a) || typed_value(b),
        Expr::Field(e, _) | Expr::Negate(e) => typed_value(e),
        Expr::Tuple(items) | Expr::Set(items) | Expr::Call(_, items) => {
            items.iter().any(typed_value)
        }
        Expr::Matrix(rows) => rows.iter().flatten().any(typed_value),
        Expr::Table { .. } => true,
        Expr::Record(fields) => fields.iter().any(|(_, v)| typed_value(v)),
        Expr::Map(items) => items.iter().any(|(k, v)| typed_value(k) || typed_value(v)),
        Expr::Comprehension {
            value,
            source,
            guard,
            ..
        } => typed_value(value) || typed_value(source) || guard.as_deref().is_some_and(typed_value),
        _ => false,
    }
}
fn needs_platform(statements: &[Statement]) -> bool {
    statements.iter().any(|s| match &s.form {
        Form::Define {
            annotation, value, ..
        } => annotation.is_some() || typed_value(value),
        Form::Evaluate(v) | Form::Update { value: v, .. } => typed_value(v),
        Form::Kind { value, nominal, .. } => {
            *nominal
                || value.contains('(')
                || value.contains("=>")
                || value.contains('@')
                || value.contains('_')
        }
        Form::Export(_) => false,
        _ => true,
    })
}

impl MechRuntime {
    pub(in crate::runtime::program) fn try_platform_root(
        &mut self,
        root: &ResolvedSource,
        durability: ResidentDurabilityPolicy,
    ) -> MResult<Option<RuntimeProgramLoadOutcome>> {
        let MechSourceCode::String(source) = &root.source else {
            if self.platform_options.explicit {
                return Err(invalid("the selected backend requires Platform source"));
            }
            return Ok(None);
        };
        let entry = Path::new(&root.name)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|name| identifier(name).is_ok())
            .unwrap_or("main");
        self.try_platform_source(entry, source, Some(&root.canonical_uri), durability)
    }

    pub(in crate::runtime::program) fn try_platform_source(
        &mut self,
        entry: &str,
        source: &str,
        uri: Option<&str>,
        durability: ResidentDurabilityPolicy,
    ) -> MResult<Option<RuntimeProgramLoadOutcome>> {
        self.ensure_program_slot_available()?;
        super::super::ensure_supported_durability(durability)?;
        self.enforce_source_byte_limit(source.len() as u64)?;
        // A document outside the Platform grammar (for example a literate
        // document or catalog module) still needs the document frontend.
        // Once parsed, no typing, linking or runtime error retries that route.
        let statements = match parse(source) {
            Ok(stmts) => stmts,
            Err(reason)
                if self.platform_options.explicit
                    || reason.contains("projects ")
                    || source.contains("writes-at-most(")
                    || source.contains("no-writes(") =>
            {
                return Err(invalid(reason));
            }
            Err(_) => return Ok(None),
        };
        if !self.platform_options.explicit {
            if document_only(&statements, &self.function_catalog) {
                return Ok(None);
            }
            if !needs_platform(&statements) {
                if common_scalar(&statements) {
                    Module::from_statements(entry, statements, &[]).map_err(invalid)?;
                }
                return Ok(None);
            }
        }
        self.config.limits.resident_limits().with(|| {
            let mut graph = Graph::default();
            graph.link(self, entry, uri, statements)?;
            self.install_platform(graph.program, entry).map(Some)
        })
    }
}

#[derive(Default)]
struct Graph {
    active: BTreeSet<String>,
    origins: BTreeMap<String, String>,
    interfaces: BTreeMap<String, Interface>,
    program: Program,
}
impl Graph {
    fn link(
        &mut self,
        runtime: &MechRuntime,
        name: &str,
        uri: Option<&str>,
        statements: Vec<Statement>,
    ) -> MResult<()> {
        if self.active.len() >= 64 || !self.active.insert(name.to_owned()) {
            return Err(invalid(format!(
                "cyclic or excessively deep import at {name}"
            )));
        }
        let mut dependencies = vec![];
        for dep in imports(&statements).collect::<BTreeSet<_>>() {
            identifier(dep).map_err(invalid)?;
            if !dep.chars().all(|c| c.is_alphanumeric() || c == '-') {
                return Err(invalid(format!("invalid module selector {dep}")));
            }
            let mut request = SourceRequest::new(format!("./{dep}.mec"));
            if let Some(uri) = uri {
                request = request.with_referrer(uri.to_owned())
            }
            let resolved = runtime
                .resolve_source(request)?
                .ok_or_else(|| invalid(format!("unresolved import {dep} from {name}")))?;
            if let Some(origin) = self.origins.get(dep) {
                if origin != &resolved.canonical_uri {
                    return Err(invalid(format!("conflicting origins for module {dep}")));
                }
            } else {
                let MechSourceCode::String(source) = &resolved.source else {
                    return Err(invalid("Platform imports require a source module"));
                };
                runtime.enforce_source_byte_limit(source.len() as u64)?;
                self.link(
                    runtime,
                    dep,
                    Some(&resolved.canonical_uri),
                    parse(source).map_err(invalid)?,
                )?;
                self.origins.insert(dep.into(), resolved.canonical_uri);
            }
            dependencies.push(self.interfaces[dep].clone());
        }
        let module = Module::from_statements(name, statements, &dependencies).map_err(invalid)?;
        let bytes = module.interface().encode().map_err(invalid)?;
        self.interfaces
            .insert(name.to_owned(), Interface::decode(&bytes).map_err(invalid)?);
        self.program.link(module).map_err(invalid)?;
        self.active.remove(name);
        Ok(())
    }
}
