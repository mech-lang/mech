//! Check the completed specializations before creating any semantic graph
//! edges. This pass examines records and witness references only. It must
//! never resolve a name or repeat numeric inference.
use super::instruction::Site;
use super::*;
use mech_syntax::document::SyntaxNode;
use std::fmt::Debug;

struct Failure(Option<SyntaxNode>, String);
type Check<T = ()> = std::result::Result<T, Failure>;

impl Extent {
    fn in_scope(&self, inputs: &[Param], output: Option<&Kind>) -> bool {
        fn axis(mut kind: &Kind, location: &MatrixAxis) -> bool {
            for &index in &location.members {
                let Kind::Tuple(fields) = kind else {
                    return false;
                };
                let Some(field) = fields.get(index) else {
                    return false;
                };
                kind = field;
            }
            matches!(kind,Kind::Matrix(_,axes) if location.axis < axes.len())
        }
        match self {
            Self::Scalar(i) => inputs.get(*i).is_some_and(
                |p| matches!(&p.kind,Kind::Numeric(n) if n.repr==Repr::U64 && n.unit.is_scalar()),
            ),
            Self::InputAxis(i, a) => inputs.get(*i).is_some_and(|p| axis(&p.kind, a)),
            Self::ResultAxis(a) => output.is_some_and(|k| axis(k, a)),
            Self::Computed(_, pair) => pair.iter().all(|e| e.in_scope(inputs, output)),
            Self::Constant(_) => true,
        }
    }
}

impl CheckedCall {
    fn verify(&self, count: usize) -> Result<()> {
        let params = &self.signature.inputs;
        if [
            params.len(),
            self.inputs.len(),
            self.functions.len(),
            self.conversions.len(),
        ]
        .iter()
        .any(|&n| n != count)
        {
            return Err("incomplete ordered argument list".into());
        }
        if let Dispatch::Constructor = self.target
            && (count != 1
                || !matches!(&*self.signature.result,Kind::Nominal{repr,..} if **repr==params[0].kind))
        {
            return Err("inconsistent nominal representation".into());
        }
        for (conditions, result) in [
            (&self.sizes.inputs, None),
            (&self.sizes.returns, Some(self.signature.result.as_ref())),
        ] {
            for (a, b) in conditions {
                if !a.in_scope(params, result) || !b.in_scope(params, result) {
                    return Err("out-of-scope extent witness".into());
                }
            }
        }
        for requirement in &self.summary.requires {
            if !matches!(params.get(requirement.input).map(|p|&p.kind),Some(Kind::Context(view)) if view.iter().any(|v|v.covers(&requirement.access)))
            {
                return Err("effect refers to an unavailable input view".into());
            }
        }
        Ok(())
    }
}

struct Verify<'a> {
    module: &'a str,
    #[cfg(test)]
    dump: Option<&'a mut String>,
}

impl Verify<'_> {
    fn record<'a, T: Debug>(&mut self, site: &'a Site<T>, what: &str) -> Check<&'a T> {
        let record = site.get().ok_or_else(|| {
            Failure(
                site.source.clone(),
                format!("{}: missing checked {what}", self.module),
            )
        })?;
        #[cfg(test)]
        if let Some(s) = self.dump.as_deref_mut() {
            use std::fmt::Write;
            let location = site.source.as_ref().map(|n| (n.id(), n.range()));
            writeln!(s, "{} {location:?} {what} {record:?}", self.module).unwrap();
        }
        Ok(record)
    }

    fn block(&mut self, stmts: &[Statement]) -> Check {
        for s in stmts {
            match &s.form {
                Form::Define { value, .. } | Form::Evaluate(value) => {
                    self.expr(value)?;
                    self.record(&s.checked, "receiver")?;
                }
                Form::Update {
                    target,
                    operator,
                    value,
                    checked,
                } => {
                    self.expr(target)?;
                    self.expr(value)?;
                    if operator == "<-" {
                        self.record(&s.checked, "provider payload")?;
                    } else if operator != "=" {
                        self.record(checked, "compound operation")?;
                    }
                }
                Form::Assert(_, guard) => self.expr(guard)?,
                // Each specialized body is visited from the instance cache.
                Form::Function(_) => {}
            }
        }
        Ok(())
    }

    fn expr(&mut self, e: &Expr) -> Check {
        match e {
            Expr::Call(_, args, site) => {
                for x in args {
                    self.expr(x)?;
                }
                self.record(site, "call")?
                    .verify(args.len())
                    .map_err(|msg| Failure(site.source.clone(), msg))?;
            }
            Expr::Project(_, _, site) => {
                self.record(site, "projection")?
                    .verify(1)
                    .map_err(|msg| Failure(site.source.clone(), msg))?;
            }
            Expr::Index(x, i, site) | Expr::Axis(x, _, i, site) => {
                self.expr(x)?;
                self.expr(i)?;
                self.record(site, "selection")?;
            }
            Expr::Binary(x, operator, y, site) => {
                self.expr(x)?;
                self.expr(y)?;
                let plan = self.record(site, "binary operation")?;
                if matches!(
                    (&plan.left, &plan.right),
                    (Kind::Numeric(_), Kind::Numeric(_))
                ) && matches!(
                    operator.as_str(),
                    "+" | "-" | "*" | "/" | "%" | "==" | "!=" | "<" | ">" | "<=" | ">="
                ) && plan.operation.is_none()
                {
                    return Err(Failure(
                        site.source.clone(),
                        format!("missing operand plan for {operator}"),
                    ));
                }
            }
            Expr::Comprehension {
                checked,
                value,
                source,
                guard,
                ..
            } => {
                self.expr(source)?;
                if let Some(g) = guard {
                    self.expr(g)?;
                }
                self.expr(value)?;
                self.record(checked, "iteration")?;
            }
            Expr::Matrix(rows) | Expr::Table { rows, .. } => {
                for x in rows.iter().flatten() {
                    self.expr(x)?;
                }
            }
            Expr::Set(xs) | Expr::Tuple(xs) => {
                for x in xs {
                    self.expr(x)?;
                }
            }
            Expr::Record(fields) => {
                for (_, x) in fields {
                    self.expr(x)?;
                }
            }
            Expr::Map(entries) => {
                for (k, v) in entries {
                    self.expr(k)?;
                    self.expr(v)?;
                }
            }
            Expr::Field(x, _, site) => {
                self.expr(x)?;
                self.record(site, "field selection")?;
            }
            Expr::Pipe { initial: x, .. } | Expr::Negate(x) => self.expr(x)?,
            Expr::Lambda(_, _, site) => {
                let f = self.record(site, "lambda")?;
                self.function(&f.body)?;
            }
            Expr::Name(_)
            | Expr::Bool(_)
            | Expr::Number(..)
            | Expr::Text(_)
            | Expr::Empty
            | Expr::Kind(_) => {}
        }
        Ok(())
    }

    fn function(&mut self, f: &Function) -> Check {
        match &f.body {
            Body::Block(stmts) => self.block(stmts)?,
            Body::Match(arms) => {
                for arm in arms {
                    if let Some(g) = &arm.guard {
                        self.expr(g)?;
                    }
                    self.expr(&arm.value)?;
                }
            }
        }
        Ok(())
    }

    fn module<'m>(&mut self, m: &'m Module) -> Check<Instances<'m>> {
        self.block(&m.globals)?;
        for stmts in m.handlers.values() {
            self.block(stmts)?;
        }
        let instances = m
            .instances
            .read()
            .map_err(|_| Failure(None, "unavailable checked instances".into()))?;
        for f in instances.values().flatten() {
            self.function(f)?;
        }
        Ok(instances)
    }
}

type Instances<'a> = std::sync::RwLockReadGuard<'a, BTreeMap<String, Vec<Arc<Function>>>>;

/// Read leases on the very cache entries that passed verification. The
/// compiler must never specialize or replace bodies during emission.
pub(crate) struct Verified<'a>(BTreeMap<&'a str, (&'a Module, Instances<'a>)>);
impl Verified<'_> {
    pub fn module(&self, name: &str) -> Option<&Module> {
        Some(self.0.get(name)?.0)
    }

    pub fn resolve(
        &self,
        origin: &str,
        site: Option<&CheckedCall>,
    ) -> Result<(&Module, &Function)> {
        let (home, key) = origin.rsplit_once('/').ok_or("missing module origin")?;
        let (module, instances) = self
            .0
            .get(home)
            .ok_or_else(|| format!("unlinked function {origin}"))?;
        // A slot may widen the write bound and forget parameter names.
        // Use the target signature for its instance, never the slot's.
        let signature = match site {
            Some(call) if matches!(call.target, Dispatch::Linked(_)) => &call.signature,
            _ => {
                let signature = &module
                    .functions
                    .get(key)
                    .ok_or("absent slot implementation")?
                    .signature;
                if site.is_some_and(|call| !call.signature.accepts(signature)) {
                    return Err("incompatible checked callback target".into());
                }
                signature
            }
        };
        let body = instances
            .get(key)
            .and_then(|list| list.iter().find(|f| &f.signature == signature))
            .ok_or_else(|| format!("missing checked specialization of {origin}"))?;
        Ok((module, body))
    }
}

impl Program {
    pub(crate) fn verify_checked<E>(
        &self,
        error: impl Fn(Option<&SyntaxNode>, String) -> E,
    ) -> std::result::Result<Verified<'_>, E> {
        let mut ready = BTreeMap::new();
        for (module, m) in &self.modules {
            let instances = Verify {
                module,
                #[cfg(test)]
                dump: None,
            }
            .module(m)
            .map_err(|Failure(site, msg)| error(site.as_ref(), msg))?;
            ready.insert(module.as_str(), (m, instances));
        }
        Ok(Verified(ready))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn specialization_dump_and_missing_operation() {
        let mut m = Module::compile(
            "units",
            "add(x<m>, y<cm>) => <m> := x + y.\na<m> := add(1<m>,25<cm>)\nb<m> := a + 1<m>",
            &[],
        )
        .unwrap();
        let dump = |m: &Module| {
            let mut text = String::new();
            Verify {
                module: "units",
                dump: Some(&mut text),
            }
            .module(m)
            .map(|_| text)
        };
        let text = dump(&m).ok().unwrap();
        assert_eq!(dump(&m).ok().unwrap(), text);
        for key in [
            "ResolvedBinary",
            "conversions",
            "CallSizes",
            "receiver",
            "residual",
        ] {
            assert!(text.contains(key), "{key}");
        }
        eprintln!("{text}");
        let Form::Define {
            value: Expr::Binary(_, _, _, site),
            ..
        } = &mut m.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let source = site.source.clone().unwrap();
        *site = Site::at(&source);
        let mut graph = Program::default();
        graph.link(m).unwrap();
        let error = graph
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("incomplete site");
        assert_eq!(error.0, source.range());
        assert!(error.1.contains("missing checked binary"));
    }
}
