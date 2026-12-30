//! Parse kirbies independently of the value namespace. In particular, a slash
//! only starts algebra when it has whitespace on both sides. Closing '>' never
//! participates in a bound expression and '=>' is one indivisible token.

use super::{Access, Contract, Kind, Kinds, Param, Signature, Size};
use crate::type_system::quantity::{BigInt, NumericKind, Repr, Unit};
use std::collections::BTreeSet;

pub(super) const MAX_DEPTH: usize = 96;

pub(super) fn ascii(source: &str) -> String {
    source.trim().replace('⟨', "<").replace('⟩', ">")
}

/// Walk at depth zero, including opening delimiters. Use byte offsets so all
/// returned slices retain the exact spelling of names and paths.
fn positions(text: &str) -> Result<Vec<(usize, char)>, String> {
    let mut stack = vec![];
    let mut out = vec![];
    for (i, c) in text.char_indices() {
        if c == '>' && text[..i].ends_with('=') {
            continue;
        }
        if stack.is_empty() {
            out.push((i, c));
        }
        match c {
            '<' | '(' | '{' | '[' => {
                if stack.len() >= MAX_DEPTH {
                    return Err("kind is too deeply nested".into());
                }
                stack.push(c);
            }
            '>' | ')' | '}' | ']' => {
                if !matches!(
                    (stack.pop(), c),
                    (Some('<'), '>') | (Some('('), ')') | (Some('{'), '}') | (Some('['), ']')
                ) {
                    return Err(format!("unmatched '{c}' in '{text}'"));
                }
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err(format!("unclosed delimiter in '{text}'"));
    }
    Ok(out)
}

pub(super) fn wrapped(text: &str, start: char, end: char) -> Result<Option<&str>, String> {
    if text.starts_with(start) && text.ends_with(end) && positions(text)?.len() == 1 {
        return Ok(Some(text[1..text.len() - 1].trim()));
    }
    Ok(None)
}

pub(super) fn kirby(text: &str) -> Result<&str, String> {
    wrapped(text, '<', '>')?.ok_or_else(|| format!("expected <kind>, found '{text}'"))
}

fn split(text: &str, delimiter: char) -> Result<Vec<&str>, String> {
    if text.trim().is_empty() {
        return Ok(vec![]);
    }
    let mut args = vec![];
    let mut from = 0;
    for (i, c) in positions(text)? {
        if c == delimiter {
            args.push(text[from..i].trim());
            from = i + 1;
        }
    }
    args.push(text[from..].trim());
    if args.contains(&"") {
        return Err(format!("empty argument in '{text}'"));
    }
    Ok(args)
}

fn cut(text: &str, delimiter: char) -> Result<Option<(&str, &str)>, String> {
    Ok(positions(text)?
        .into_iter()
        .find(|(_, c)| *c == delimiter)
        .map(|(i, _)| (text[..i].trim(), text[i + 1..].trim())))
}

pub(super) fn operator<'a>(
    text: &'a str,
    operators: &[char],
) -> Result<Option<(&'a str, char, &'a str)>, String> {
    for (i, c) in positions(text)?.into_iter().rev() {
        if !operators.contains(&c) {
            continue;
        }
        let (a, b) = (&text[..i], &text[i + 1..]);
        // In "2 * *n" the second star introduces a size binder.
        if c == '*' && a.trim_end().ends_with(['+', '*']) && !b.starts_with(char::is_whitespace) {
            continue;
        }
        match (
            a.ends_with(char::is_whitespace),
            b.starts_with(char::is_whitespace),
        ) {
            (true, true) => return Ok(Some((a.trim(), c, b.trim()))),
            (false, false) => {}
            _ => {
                return Err(format!(
                    "'{c}' requires whitespace on both sides in '{text}'"
                ));
            }
        }
    }
    Ok(None)
}

pub(super) fn annotated(text: &str) -> Result<(&str, &str), String> {
    let index = positions(text)?
        .into_iter()
        .find(|(_, c)| *c == '<')
        .map(|(i, _)| i)
        .ok_or_else(|| format!("missing annotation in '{text}'"))?;
    Ok((text[..index].trim(), kirby(&text[index..])?))
}

pub(super) fn application(text: &str) -> Result<(&str, Vec<&str>), String> {
    if let Some((i, _)) = positions(text)?.into_iter().find(|(_, c)| *c == '(') {
        let body = wrapped(&text[i..], '(', ')')?
            .ok_or_else(|| format!("invalid application '{text}'"))?;
        Ok((text[..i].trim(), split(body, ',')?))
    } else {
        Ok((text, vec![]))
    }
}

use super::kind_identifier as identifier;

pub(super) fn integer(text: &str, signed: bool) -> Result<BigInt, String> {
    let digits = if signed {
        text.strip_prefix('-').unwrap_or(text)
    } else {
        text
    };
    if digits
        .split('_')
        .any(|s| s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()))
    {
        return Err(format!("expected an integer literal, found '{text}'"));
    }
    text.replace('_', "")
        .parse()
        .map_err(|_| format!("invalid integer '{text}'"))
}

fn algebra(a: Kind, op: char, b: Kind) -> Result<Kind, String> {
    let combine = |x: Unit, y: Unit| {
        if op == '*' {
            x.product(&y)
        } else {
            x.quotient(&y)
        }
    };
    match (a, b) {
        (Kind::Dimension(x), Kind::Dimension(y)) => Ok(Kind::Dimension(combine(x, y)?)),
        (Kind::Dimension(x), Kind::Unit(y)) if y.is_scalar() => Ok(Kind::Dimension(combine(x, y)?)),
        (Kind::Unit(x), Kind::Dimension(y)) if x.is_scalar() => Ok(Kind::Dimension(combine(x, y)?)),
        (Kind::Unit(x), Kind::Unit(y)) => Ok(Kind::Unit(combine(x, y)?)),
        _ => Err(
            "expected two dimensions or two units, parenthesize a compound unit before '_'".into(),
        ),
    }
}

fn power(a: Kind, exponent: &str) -> Result<Kind, String> {
    let n = exponent
        .parse()
        .map_err(|_| format!("expected an integer power, found '{exponent}'"))?;
    match a {
        Kind::Dimension(x) => Ok(Kind::Dimension(x.power(n)?)),
        Kind::Unit(x) => Ok(Kind::Unit(x.power(n)?)),
        _ => Err("only dimensions or units can be raised to a power in a kind".into()),
    }
}

impl Kinds {
    pub(super) fn parse(&self, text: &str, depth: usize) -> Result<Kind, String> {
        if depth >= MAX_DEPTH {
            return Err("kind expression is too deeply nested".into());
        }
        let text = text.trim();
        let depth = depth + 1;
        let parse = |s: &str| self.parse(s, depth);
        let value = |s: &str| parse(s)?.concrete();
        let extent = |s: &str| -> Result<Size, String> {
            if s == "_" {
                return Ok(Size::Any);
            }
            if s.starts_with(|c: char| c.is_ascii_digit()) && s.contains('<') {
                let (literal, annotation) = annotated(s)?;
                let n = integer(literal, false)?;
                let Kind::Numeric(number) = value(annotation)? else {
                    return Err("an extent requires an integer kind".into());
                };
                if !number.unit.is_scalar() || !number.bounds().is_some_and(|b| b.contains(&n)) {
                    return Err(format!("extent {literal} is outside <{annotation}>"));
                }
                return Size::parse(literal);
            }
            Size::parse(s)
        };
        let matrix = |element: Kind, axes: &[&str]| -> Result<Kind, String> {
            let axes = axes.iter().copied().map(extent).collect::<Result<_, _>>()?;
            Ok(Kind::Matrix(Box::new(element.concrete()?), axes))
        };
        // Resolve only an arrow at this boundary. Never normalize the
        // whole string, which also carries nominal names and typed paths.
        if let Some((left, result)) = positions(text)?.into_iter().find_map(|(i, c)| {
            let result = match c {
                '=' => text[i..].strip_prefix("=>")?,
                '⇒' => text[i..].strip_prefix('⇒')?,
                _ => return None,
            };
            Some((text[..i].trim(), result.trim()))
        }) {
            let args = if let Some(group) = wrapped(left, '(', ')')? {
                split(group, ',')?
            } else {
                vec![left]
            };
            return self.signature(&args, result, depth);
        }
        // Parameter and nominal declaration parsing consume their own
        // mode marker. No other kind occurrence can introduce a transfer.
        if text.ends_with('!') {
            return Err(
                "transfer marker requires a function input or an affine declaration".into(),
            );
        }
        if let Some(inner) = text.strip_suffix('?') {
            return Ok(Kind::Option(Box::new(value(inner)?)));
        }
        if let Some(table) = text.strip_prefix('|') {
            let (columns, suffix) = cut(table, '|')?.ok_or("missing closing '|' in table kind")?;
            let rows = match suffix {
                "" | ":_" => Size::Any,
                _ => extent(suffix.strip_prefix(':').ok_or("expected table row count")?)?,
            };
            let fields = self.fields(columns, depth)?;
            if fields.is_empty() {
                return Err("a table requires at least one column".into());
            }
            return Ok(Kind::Table(fields, rows));
        }
        if let Some((base, suffix)) = cut(text, ':')? {
            if let Some(element) = wrapped(base, '[', ']')? {
                if suffix.is_empty() {
                    return Err("expected a matrix extent after ':'".into());
                }
                return matrix(parse(element)?, &split(suffix, ',')?);
            }
            if !suffix.contains("..")
                && let Kind::Set(key) = value(base)?
            {
                return match extent(suffix)? {
                    Size::Any => Ok(Kind::Set(key)),
                    Size::Fixed(n) => Ok(Kind::ExactSet(key, n)),
                    _ => Err("expected a constant set cardinality".into()),
                };
            }
            let Some((lo, hi)) = suffix.split_once("..") else {
                return Err(format!("invalid interval '{suffix}'"));
            };
            return value(base)?.interval(
                Size::bound(lo)?,
                Size::bound(hi.strip_prefix('=').unwrap_or(hi))?,
                hi.starts_with('='),
            );
        }
        if let Some((a, op, b)) = operator(text, &['*', '/'])? {
            return algebra(parse(a)?, op, parse(b)?);
        }
        if let Some((a, _, b)) = operator(text, &['^'])? {
            return power(parse(a)?, b);
        }
        if let Some((unit, repr)) = cut(text, '_')? {
            if text.contains(" _") || text.contains("_ ") || repr.contains('_') {
                return Err("expected one '_' joining a unit and numeric representation".into());
            }
            return self.quantity(unit, repr, depth);
        }
        if let Some(element) = wrapped(text, '[', ']')? {
            return matrix(parse(element)?, &[]);
        }
        if let Some(inner) = wrapped(text, '<', '>')? {
            return Ok(Kind::Meta(Box::new(value(inner)?)));
        }
        if let Some(inner) = wrapped(text, '(', ')')? {
            let args = split(inner, ',')?;
            if args.len() == 1 {
                return parse(args[0]);
            }
            return Ok(Kind::Tuple(
                args.iter().map(|s| value(s)).collect::<Result<_, _>>()?,
            ));
        }
        if let Some(inner) = wrapped(text, '{', '}')? {
            if let Some((key, element)) = cut(inner, ':')? {
                // A numeric suffix belongs to the matrix key's axes.
                // A kind after the colon still introduces a map value.
                if wrapped(key, '[', ']')?.is_some()
                    && element.starts_with(|c: char| c.is_ascii_digit() || c == '_')
                {
                    return Ok(Kind::Set(Box::new(value(inner)?)));
                }
                return Ok(Kind::Map(Box::new(value(key)?), Box::new(value(element)?)));
            }
            if positions(inner)?.iter().any(|(i, c)| *c == '<' && *i != 0) {
                return Ok(Kind::Record(self.fields(inner, depth)?));
            }
            return Ok(Kind::Set(Box::new(value(inner)?)));
        }
        if let Some(context) = text.strip_prefix('@') {
            let inner =
                wrapped(context, '{', '}')?.ok_or_else(|| format!("invalid context '{text}'"))?;
            return self.context(&split(inner, ',')?, depth);
        }
        if text == "*" {
            return Ok(Kind::Any);
        }
        if let Some(var) = text.strip_prefix('*') {
            identifier(var)?;
            if self
                .definitions
                .get(var)
                .is_some_and(|d| matches!(d.kind, Kind::Parameter(_)))
            {
                return Err(format!("duplicate kind binder '*{var}'"));
            }
            return Ok(Kind::Parameter(var.into()));
        }
        if text.contains('(') {
            let (name, args) = application(text)?;
            return match (name, args.as_slice()) {
                ("matrix", [k, axes @ ..]) => matrix(parse(k)?, axes),
                ("set", [k]) => Ok(Kind::Set(Box::new(value(k)?))),
                ("map", [k, v]) => Ok(Kind::Map(Box::new(value(k)?), Box::new(value(v)?))),
                ("tuple", items) => Ok(Kind::Tuple(
                    items.iter().map(|s| value(s)).collect::<Result<_, _>>()?,
                )),
                ("record", fields) => Ok(Kind::Record(self.record(fields, depth)?)),
                ("option", [k]) => Ok(Kind::Option(Box::new(value(k)?))),
                ("kind", [k]) => Ok(Kind::Meta(Box::new(value(k)?))),
                ("interval" | "interval-open-end", [k, lo, hi]) => {
                    value(k)?.interval(Size::bound(lo)?, Size::bound(hi)?, name == "interval")
                }
                ("complex", [component]) => {
                    let repr = match *component {
                        "f32" => Repr::C32,
                        "f64" => Repr::C64,
                        "r64" => Repr::Cr64,
                        _ => return Err(format!("unsupported complex component '{component}'")),
                    };
                    Ok(Kind::Numeric(NumericKind::scalar(repr)))
                }
                ("quantity", [unit, repr]) => self.quantity(unit, repr, depth),
                ("product" | "quotient", [a, b]) => algebra(
                    parse(a)?,
                    if name == "product" { '*' } else { '/' },
                    parse(b)?,
                ),
                ("power-of", [unit, n]) => power(parse(unit)?, n),
                ("function", [inputs, result]) => {
                    let ("inputs", args) = application(inputs)? else {
                        return Err("expected inputs(...)".into());
                    };
                    self.signature(&args, result, depth)
                }
                ("context", clauses) => self.context(clauses, depth),
                ("no-writes", [k]) | ("writes-at-most", [k, _]) => {
                    let limit = if name == "no-writes" {
                        0
                    } else {
                        u64::try_from(integer(args[1], false)?)
                            .map_err(|_| "write bound must fit u64")?
                    };
                    let Kind::Function(mut signature) = parse(k)? else {
                        return Err(format!("{name} requires a function kind"));
                    };
                    signature.writes = Some(
                        signature
                            .writes
                            .map_or(limit, |previous| previous.min(limit)),
                    );
                    Ok(Kind::Function(signature))
                }
                _ => self.instantiate(name, &args, depth),
            };
        }
        self.bare_kind(text)
    }

    fn fields(&self, text: &str, depth: usize) -> Result<Vec<(String, Kind)>, String> {
        let mut fields = vec![];
        let mut start = 0;
        for (i, c) in positions(text)? {
            if c == ',' || c.is_whitespace() {
                if i > start {
                    fields.push(&text[start..i]);
                }
                start = i + c.len_utf8();
            }
        }
        if start < text.len() {
            fields.push(&text[start..]);
        }
        self.record(&fields, depth)
    }

    fn record(&self, fields: &[&str], depth: usize) -> Result<Vec<(String, Kind)>, String> {
        let mut output = Vec::new();
        let mut names = BTreeSet::new();
        for field in fields {
            let (name, annotation) = annotated(field)?;
            identifier(name)?;
            if !names.insert(name) {
                return Err(format!("duplicate field '{name}'"));
            }
            output.push((name.into(), self.parse(annotation, depth)?.concrete()?));
        }
        Ok(output)
    }

    fn context(&self, clauses: &[&str], depth: usize) -> Result<Kind, String> {
        let mut accesses = vec![];
        for clause in clauses {
            let (operation, args) = application(clause)?;
            let [target] = args.as_slice() else {
                return Err(format!("expected one path for '{operation}'"));
            };
            identifier(
                operation
                    .strip_prefix(':')
                    .ok_or_else(|| format!("expected operation atom in '{clause}'"))?,
            )?;
            let (path, payload) = if target.contains('<') {
                let (path, kind) = annotated(target)?;
                (path, Some(self.parse(kind, depth)?.concrete()?))
            } else {
                (*target, None)
            };
            if !crate::type_system::turn::is_valid_scope(path) {
                return Err(format!("invalid context path '{path}'"));
            }
            let access = Access {
                operation: operation.into(),
                path: path.into(),
                payload,
            };
            if accesses
                .iter()
                .any(|earlier: &Access| earlier.path == path && earlier.operation == operation)
            {
                return Err(format!("duplicate capability '{operation}({path})'"));
            }
            accesses.push(access);
        }
        Ok(Kind::Context(accesses))
    }

    fn quantity(
        &self,
        expression: &str,
        representation: &str,
        depth: usize,
    ) -> Result<Kind, String> {
        let repr = Repr::parse(representation).ok_or_else(|| {
            format!("expected a numeric representation, found '{representation}'")
        })?;
        if let Some(binder) = expression.strip_prefix('*') {
            let (name, constraint) = annotated(binder)?;
            identifier(name)?;
            if self.unit_parameters.contains_key(name) {
                return Err(format!("duplicate unit binder '*{name}'"));
            }
            let ("unit", args) = application(constraint)? else {
                return Err("expected unit(dimension)".into());
            };
            let [dim] = args.as_slice() else {
                return Err("unit requires one dimension".into());
            };
            let Kind::Dimension(dim) = self.parse(dim, depth)? else {
                return Err("expected a dimension".into());
            };
            return Ok(Kind::QuantityParameter {
                unit: Unit::base(&format!("*{name}")),
                repr,
                parameters: vec![(name.into(), dim)],
            });
        }
        let Kind::Unit(unit) = self.parse(expression, depth)? else {
            return Err(format!("expected unit '{expression}'"));
        };
        let parameters: Vec<_> = self
            .unit_parameters
            .iter()
            .filter(|(name, _)| unit.dimensions().contains_key(&format!("*{name}")))
            .map(|(n, d)| (n.clone(), d.clone()))
            .collect();
        if parameters.is_empty() {
            Ok(Kind::Numeric(NumericKind::new(repr, unit)?))
        } else {
            Ok(Kind::QuantityParameter {
                unit,
                repr,
                parameters,
            })
        }
    }

    pub(super) fn temporal_position<'a>(
        &self,
        text: &'a str,
    ) -> Result<(&'a str, Contract), String> {
        use crate::type_system::temporal::Clause;
        // Arrows bind first. A suffix on the right belongs to the result.
        let mut tilde = None;
        for (i, c) in positions(text)? {
            if c == '⇒' || c == '=' && text[i..].starts_with("=>") {
                return Ok((text, Contract::Any));
            }
            if c == '~' && tilde.replace(i).is_some() {
                return Err("only one temporal clause per value".into());
            }
        }
        let payload = tilde.map_or(text, |at| &text[..at]).trim_end();
        let base = payload.strip_suffix('!').unwrap_or(payload).trim_end();
        let inherited = self
            .definitions
            .get(base)
            .map_or(Contract::Any, |decl| decl.temporal.clone());
        let Some(at) = tilde else {
            return Ok((payload, inherited));
        };
        if !inherited.unrestricted() {
            return Err("alias already has a temporal clause".into());
        }
        let clause = Clause::parse(&text[at..])?;
        let contract = match clause {
            Clause::Constant => Contract::Constant,
            Clause::Fixed => Contract::Fixed,
            Clause::Fresh(event) => Contract::Fresh(self.event(event)?),
            Clause::On(_) => Contract::on(
                clause
                    .events()
                    .map(|name| self.event(name))
                    .collect::<Result<_, _>>()?,
            )?,
        };
        Ok((payload, contract))
    }

    pub(super) fn param(&self, name: &str, text: &str, depth: usize) -> Result<Param, String> {
        if !name.is_empty() {
            identifier(name.strip_prefix('@').unwrap_or(name))?;
        }
        let (text, temporal) = self.temporal_position(text)?;
        let kind = self
            .parse(text.strip_suffix('!').unwrap_or(text), depth)?
            .concrete()?;
        Ok(Param {
            temporal,
            name: (!name.is_empty()).then(|| name.into()),
            kind,
            consume: text.ends_with('!'),
        })
    }

    fn signature(&self, inputs: &[&str], result: &str, depth: usize) -> Result<Kind, String> {
        let fields = inputs.iter().map(|arg| {
            if arg.starts_with('[') && cut(arg, ':')?.is_some() && inputs.len() > 1 {
                return Err("name input parameters to delimit matrix extents".into());
            }
            if positions(arg)?.iter().any(|(i, c)| *c == '<' && *i > 0) {
                annotated(arg)
            } else {
                Ok(("", *arg))
            }
        });
        // An enclosing signature or declaration may bind a size referenced
        // here. Validate once that entire boundary is available.
        self.callable(fields, &[result], depth).map(Kind::Function)
    }

    /// Resolve retained parameter annotations and a result as a single
    /// signature, with the same rules as either function-kind notation.
    pub fn resolve_signature(
        &self,
        inputs: &[(String, String)],
        result: &str,
    ) -> Result<Signature, String> {
        self.resolve_signature_outputs(inputs, &[result])
    }

    /// All output annotations share the input binders. Preserve each
    /// annotation intact, including commas in shapes and nested tuples.
    pub fn resolve_signature_outputs(
        &self,
        inputs: &[(String, String)],
        results: &[&str],
    ) -> Result<Signature, String> {
        let annotations = inputs
            .iter()
            .map(|(_, text)| ascii(text))
            .collect::<Vec<_>>();
        let fields = inputs
            .iter()
            .zip(&annotations)
            .map(|((name, _), text)| Ok((name.as_str(), kirby(text)?)));
        let outputs = results
            .iter()
            .map(|result| ascii(result))
            .collect::<Vec<_>>();
        let results = outputs
            .iter()
            .map(|text| kirby(text))
            .collect::<Result<Vec<_>, _>>()?;
        let signature = self.callable(fields, &results, 0)?;
        signature.validate()?;
        Ok(signature)
    }

    fn callable<'a>(
        &self,
        fields: impl Iterator<Item = Result<(&'a str, &'a str), String>>,
        results: &[&str],
        depth: usize,
    ) -> Result<Signature, String> {
        let mut scope = self.clone();
        let mut inputs = Vec::new();
        for field in fields {
            let (name, kind) = field?;
            let param = scope.param(name, kind, depth)?;
            scope.bind_parameters(&param.kind)?;
            inputs.push(param);
        }
        let (payloads, mut guarantees): (Vec<_>, Vec<_>) = results
            .iter()
            .map(|t| scope.temporal_position(t))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .unzip();
        if guarantees.iter().all(Contract::unrestricted) {
            guarantees.clear();
        }
        let results = payloads.as_slice();
        let resolve = |text: &&str| scope.parse(text, depth)?.concrete();
        let result = match results {
            [] => return Err("missing result kind".into()),
            [one] => resolve(one)?,
            many => Kind::Tuple(many.iter().map(resolve).collect::<Result<_, _>>()?),
        };
        Ok(Signature {
            guarantees,
            inputs,
            result: Box::new(result),
            writes: None,
        })
    }
}
