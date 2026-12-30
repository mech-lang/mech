//! Canonical kirbies are scoped. A normalized identity is printable only when
//! its spelling resolves back to the same declaration, unit and guarantees.

use super::*;

impl Kinds {
    fn temporal_suffix(&self, contract: &Contract) -> Result<String, String> {
        if contract.unrestricted() {
            return Ok(String::new());
        }
        let spelling = contract.format_with(|event| {
            if self.event(event.name()).as_ref() == Ok(event) {
                return Ok(event.name().into());
            }
            self.events
                .iter()
                .find(|(_, candidate)| *candidate == event)
                .map(|(alias, _)| alias.clone())
                .ok_or_else(|| format!("no visible name for producer {}", event.name()))
        })?;
        Ok(format!(" ~ {spelling}"))
    }

    /// Emit an ASCII kirby in this scope. Never expose a private nominal
    /// representation or silently replace an unknown scale by its reference.
    pub fn format(&self, kind: &Kind) -> Result<String, String> {
        let text = format!("<{}>", self.render(kind, false)?);
        if self.suffix(&text).as_ref() != Ok(kind) {
            return Err("no unambiguous spelling for this kind in the current scope".into());
        }
        Ok(text)
    }

    /// Preserve the difference between an open suffix and a fixed quantity.
    pub fn format_annotation(&self, source: &str) -> Result<String, String> {
        let canonical = parse::ascii(source);
        let (payload, contract) = self.temporal_position(parse::kirby(&canonical)?)?;
        let kind = self.parse(payload, 0)?;
        let text = format!(
            "<{}{}>",
            self.render(&kind, false)?,
            self.temporal_suffix(&contract)?
        );
        let (printed, guarantee) = self.temporal_position(parse::kirby(&text)?)?;
        if guarantee != contract || self.parse(printed, 0)? != kind {
            return Err("no unambiguous spelling for this annotation".into());
        }
        Ok(text)
    }

    /// An argument that contains commas must be self-delimiting. In particular,
    /// render a shaped matrix in named form inside a tuple or argument list.
    fn render(&self, kind: &Kind, argument: bool) -> Result<String, String> {
        let item = |k: &Kind| self.render(k, true);
        let body = |k: &Kind| self.render(k, false);
        let fields = |ks: &[(String, Kind)]| {
            ks.iter()
                .map(|(name, k)| Ok(format!("{name}<{}>", body(k)?)))
                .collect::<Result<Vec<_>, String>>()
                .map(|xs| xs.join(", "))
        };
        Ok(match kind {
            Kind::Any => "*".into(),
            Kind::Bool => "bool".into(),
            Kind::Index => "index".into(),
            Kind::Id => "id".into(),
            Kind::Dynamic => "*".into(),
            Kind::Atom(_) | Kind::Enum { .. } => self
                .definitions
                .iter()
                .find(|(_, declaration)| declaration.kind == *kind)
                .map(|(name, _)| name.clone())
                .ok_or("no visible declaration for this nominal kind")?,
            Kind::String => "string".into(),
            Kind::Parameter(n) => {
                if self.definitions.get(n).is_some_and(|d| d.kind == *kind) {
                    n.clone()
                } else {
                    format!("*{n}")
                }
            }
            Kind::QuantityKey(_) => {
                return Err("an inferred mixed quantity key has no single source unit".into());
            }
            Kind::Numeric(number) => {
                let mut text = self.quantity_text(&number.unit, number.repr)?;
                if let Some(bounds) = &number.interval {
                    text.push_str(&format!(":{}..={}", bounds.lo, bounds.hi));
                }
                text
            }
            Kind::Refinement(base, lo, hi, closed) => {
                let end = if *closed { "..=" } else { ".." };
                format!("{}:{}{end}{}", body(base)?, size(lo), size(hi))
            }
            Kind::Matrix(element, axes) if axes.is_empty() => format!("[{}]", body(element)?),
            Kind::Matrix(element, axes) => {
                let shape = axes.iter().map(size).collect::<Vec<_>>();
                if argument {
                    format!("matrix({}, {})", item(element)?, shape.join(", "))
                } else {
                    format!("[{}]:{}", body(element)?, shape.join(","))
                }
            }
            Kind::Tuple(elements) => {
                let values = elements
                    .iter()
                    .map(item)
                    .collect::<Result<Vec<_>, _>>()?
                    .join(", ");
                if elements.len() == 1 {
                    format!("tuple({values})")
                } else {
                    format!("({values})")
                }
            }
            Kind::Record(ks) if ks.is_empty() => "record()".into(),
            Kind::Record(ks) => format!("{{{}}}", fields(ks)?),
            Kind::Table(ks, rows) => {
                let mut table = format!("|{}|", fields(ks)?);
                if !matches!(rows, Size::Any) {
                    table.push_str(&format!(":{}", size(rows)));
                }
                if argument && ks.len() > 1 {
                    format!("({table})")
                } else {
                    table
                }
            }
            Kind::Set(element) => format!("set({})", item(element)?),
            Kind::ExactSet(element, count) => format!("set({}):{count}", item(element)?),
            Kind::Map(k, v) => format!("map({}, {})", item(k)?, item(v)?),
            Kind::Option(k) if matches!(**k, Kind::Function(_)) => format!("option({})", item(k)?),
            Kind::Option(k) => format!("{}?", self.render(k, argument)?),
            Kind::Meta(k) => format!("<{}>", body(k)?),
            Kind::Context(view) => {
                let clauses = view
                    .iter()
                    .map(|a| {
                        let payload = match &a.payload {
                            Some(k) => format!("<{}>", body(k)?),
                            None => String::new(),
                        };
                        Ok(format!("{}({}{payload})", a.operation, a.path))
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                format!("@{{{}}}", clauses.join(", "))
            }
            Kind::Function(sig) => {
                let mut scope = self.clone();
                let mut inputs = vec![];
                for param in &sig.inputs {
                    let mut text = scope.render(&param.kind, param.name.is_none())?;
                    if param.consume {
                        text.push('!');
                    }
                    text.push_str(&scope.temporal_suffix(&param.temporal)?);
                    if let Some(name) = &param.name {
                        text = format!("{name}<{text}>");
                    } else if matches!(param.kind, Kind::Function(_)) {
                        text = format!("({text})");
                    }
                    inputs.push(text);
                    scope.bind_parameters(&param.kind)?;
                }
                let left = match sig.inputs.as_slice() {
                    [
                        Param {
                            name: None, kind, ..
                        },
                    ] if !matches!(kind, Kind::Tuple(_) | Kind::Function(_)) => inputs.remove(0),
                    _ => format!("({})", inputs.join(", ")),
                };
                let result = scope.render(&sig.result, argument || sig.writes.is_some())?;
                let suffix = sig
                    .guarantees
                    .first()
                    .map(|g| scope.temporal_suffix(g))
                    .transpose()?
                    .unwrap_or_default();
                let arrow = format!("{left} => {result}{suffix}");
                match sig.writes {
                    Some(0) => format!("no-writes({arrow})"),
                    Some(n) => format!("writes-at-most({arrow}, {n})"),
                    None => arrow,
                }
            }
            Kind::Nominal {
                origin,
                args,
                sizes,
                ..
            } => {
                let candidates = self.definitions.iter().filter(|(_, decl)| {
                    matches!(&decl.kind,
                    Kind::Nominal{origin: candidate,..} if candidate==origin)
                });
                let (name, decl) = candidates
                    .min_by_key(|(_, decl)| decl.origin() != origin)
                    .ok_or_else(|| format!("nominal kind '{origin}' has no visible name"))?;
                let mut kinds = args.iter();
                let mut extents = sizes.iter();
                let mut params = vec![];
                for role in &decl.parameters {
                    params.push(match role {
                        Formal::Kind(_) => {
                            item(kinds.next().ok_or("missing nominal kind argument")?)?
                        }
                        Formal::Size(_) => {
                            size(extents.next().ok_or("missing nominal size argument")?)
                        }
                    });
                }
                if params.is_empty() {
                    name.clone()
                } else {
                    format!("{name}({})", params.join(", "))
                }
            }
            Kind::Unit(unit) => self.unit_text(unit, false)?,
            Kind::Dimension(dim) => self.unit_text(dim, true)?,
            Kind::QuantityParameter {
                unit,
                repr,
                parameters,
            } => {
                if let [(n, dim)] = parameters.as_slice()
                    && !self.unit_parameters.contains_key(n)
                    && *unit == Unit::base(&format!("*{n}"))
                {
                    format!(
                        "quantity(*{n}<unit({})>, {})",
                        self.unit_text(dim, true)?,
                        repr.name()
                    )
                } else {
                    self.quantity_text(unit, *repr)?
                }
            }
        })
    }

    fn quantity_text(&self, unit: &Unit, repr: Repr) -> Result<String, String> {
        if unit.is_scalar() {
            return Ok(repr.name().to_owned());
        }
        let text = self.unit_text(unit, false)?;
        if text.contains(' ') {
            Ok(format!("({text})_{}", repr.name()))
        } else {
            Ok(format!("{text}_{}", repr.name()))
        }
    }

    fn unit_text(&self, target: &Unit, dimension: bool) -> Result<String, String> {
        // Prefer a single unshadowed name. A slash inside a name stays tight,
        // whereas algebra on independent names always uses spaced operators.
        const UNITS: &[&str] = &[
            "1", "m", "mm", "cm", "km", "in", "ft", "s", "ms", "min", "h", "kg", "g", "K", "A",
            "mol", "cd", "m/s", "m/s^2", "km/h", "Hz", "N", "J", "W", "V", "Ohm", "Ω",
        ];
        const DIMENSIONS: &[&str] = &[
            "length",
            "time",
            "mass",
            "temperature",
            "current",
            "amount",
            "luminous-intensity",
        ];
        let builtins = if dimension { DIMENSIONS } else { UNITS };
        let mut symbols = BTreeMap::new();
        for name in builtins
            .iter()
            .copied()
            .chain(self.definitions.keys().map(String::as_str))
            .chain(self.unit_parameters.keys().map(String::as_str))
        {
            match (dimension, self.bare_kind(name)) {
                (true, Ok(Kind::Dimension(unit))) | (false, Ok(Kind::Unit(unit))) => {
                    if &unit == target {
                        return Ok(name.to_owned());
                    }
                    symbols.entry(unit).or_insert(name);
                }
                _ => {}
            }
        }
        for (base, name) in &symbols {
            if let Ok(rhs) = base.quotient(target)
                && let Some(other) = symbols.get(&rhs)
            {
                return Ok(format!("{name} / {other}"));
            }
            if let Ok(rhs) = target.quotient(base)
                && let Some(other) = symbols.get(&rhs)
            {
                return Ok(format!("{name} * {other}"));
            }
        }
        if target == &target.reference() && !target.is_dimensionless() {
            let mut factors = vec![];
            for (symbol, n) in target.dimensions() {
                let base = symbols
                    .get(&Unit::base(symbol))
                    .ok_or("no visible reference unit for this kind")?;
                factors.push(if *n == 1 {
                    base.to_string()
                } else {
                    format!("{base} ^ {n}")
                });
            }
            return Ok(factors.join(" * "));
        }
        Err("no visible spelling for this exact unit scale".into())
    }
}

fn size(term: &Size) -> String {
    match term {
        Size::Any => "*".into(),
        Size::Fixed(n) => n.to_string(),
        Size::Integer(n) => n.to_string(),
        Size::Name(name) => name.clone(),
        Size::Bind(name) => format!("*{name}"),
        Size::Add(a, b) => format!("({} + {})", size(a), size(b)),
        Size::Mul(a, b) => format!("({} * {})", size(a), size(b)),
        Size::Min(a, b) => format!("min({}, {})", size(a), size(b)),
        Size::Max(a, b) => format!("max({}, {})", size(a), size(b)),
    }
}
