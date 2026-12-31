//! Draft 16 kinds. Declarations store resolved templates in their defining scope.
//! Aliases and selective imports never parse another module's source in the caller.

mod format;
mod parse;
mod size;
mod specialize;

use crate::type_system::quantity::{NumericKind, Repr, Unit};
use std::collections::{BTreeMap, BTreeSet};

pub use size::Size;
pub use super::turn::temporal::{Contract, Event};
use specialize::Substitution;

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Any,
    Bool,
    String,
    Numeric(NumericKind),
    /// A bound still depends on a size witness. The flag denotes an inclusive end.
    Refinement(Box<Kind>, Size, Size, bool),
    Matrix(Box<Kind>, Vec<Size>),
    Tuple(Vec<Kind>),
    Record(Vec<(String, Kind)>),
    Table(Vec<(String, Kind)>, Size),
    Set(Box<Kind>),
    Map(Box<Kind>, Box<Kind>),
    Option(Box<Kind>),
    Meta(Box<Kind>),
    Context(Vec<Access>),
    Function(Signature),
    Nominal {
        origin: String,
        args: Vec<Kind>,
        sizes: Vec<Size>,
        repr: Box<Kind>,
        affine: bool,
    },
    Parameter(String),
    Unit(Unit),
    Dimension(Unit),
    /// Each free unit symbol retains its required dimension until specialization.
    QuantityParameter {
        unit: Unit,
        repr: Repr,
        parameters: Vec<(String, Unit)>,
    },
    /// Canonical Platform tags retain the declaration, including variant
    /// order and closed payload schemas, across body-free interfaces.
    Atom(crate::NominalKey),
    Enum {
        key: crate::NominalKey,
        // Reusing a checked branch must not copy every nested alternative.
        variants: std::sync::Arc<[crate::EnumVariantSchema]>,
    },
    /// Inferred equality domain of keys with distinct storage units. The
    /// reference unit carries the dimension. The representation is the
    /// comparison peer for open queries, never a store for the keys.
    QuantityKey(NumericKind),
    /// A Platform index retains its own storage contract. It is not an
    /// integer representation and cannot enter arithmetic by coercion.
    Index,
    /// An opaque field selector, distinct from text and numeric ordinals.
    Id,
    /// An addressable Dynamic envelope with its own runtime schema.
    /// Unlike Any, this is a concrete storage kind and cannot be inferred
    /// as a concrete operand or unwrapped without a checked projection.
    Dynamic,
    /// A declared number of distinct keys, independent of the source
    /// matrix shape. Keep the unsized Set encoding unchanged.
    ExactSet(Box<Kind>, u64),
}

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: Option<String>,
    pub kind: Kind,
    pub consume: bool,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Contract::unrestricted")
    )]
    pub temporal: Contract,
}

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub inputs: Vec<Param>,
    pub result: Box<Kind>,
    /// Named results retain separate guarantees even when packed as a tuple.
    /// Empty denotes a signature without result requirements.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub guarantees: Vec<Contract>,
    /// None means there is no explicit finite contract.
    pub writes: Option<u64>,
}

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    pub operation: String,
    pub path: String,
    pub payload: Option<Kind>,
}

impl Access {
    /// Select the most specific clause before applying the payload contract.
    pub fn for_path<'a>(view: &'a [Self], operation: &str, path: &str) -> Option<&'a Self> {
        view.iter()
            .filter(|a| {
                a.operation == operation
                    && crate::type_system::context_path::path_covers(&a.path, path)
            })
            .max_by_key(|a| a.path.len())
    }

    pub fn covers(&self, required: &Self) -> bool {
        self.operation == required.operation
            && self.payload == required.payload
            && crate::type_system::turn::path_covers(&self.path, &required.path)
    }
}

impl Kind {
    /// Preserve the declared variant schema as well as its nominal identity.
    pub fn tag_kind(schema: &crate::SchemaBody) -> Option<Self> {
        match schema {
            crate::SchemaBody::Atom(key) => Some(Self::Atom(*key)),
            crate::SchemaBody::Enum { key, variants } => Some(Self::Enum {
                key: *key,
                variants: variants.clone(),
            }),
            _ => None,
        }
    }

    pub fn tag_schema(&self) -> Option<crate::SchemaDraft> {
        let body = match self {
            Self::Atom(key) => crate::SchemaBody::Atom(*key),
            Self::Enum { key, variants } => crate::SchemaBody::Enum {
                key: *key,
                variants: variants.clone(),
            },
            _ => return None,
        };
        Some(crate::SchemaDraft {
            body,
            dimension_parameters: Box::new([]),
        })
    }

    /// Closed tag schemas in a decoded interface must meet the same rules
    /// as the defining declaration, even below a container or arrow.
    pub fn validate_tags(&self) -> Result<(), String> {
        if self.any_kind(&mut |kind| match kind {
            Self::Enum { variants, .. } => {
                variants.is_empty()
                    || kind
                        .tag_schema()
                        .is_some_and(|schema| schema.finalize_ref().is_err())
            }
            Self::Nominal { repr, .. } => repr.validate_tags().is_err(),
            _ => false,
        }) {
            return Err("invalid enum declaration schema".into());
        }
        Ok(())
    }

    pub fn affine(&self) -> bool {
        match self {
            Self::Nominal { affine, repr, .. } => *affine || repr.affine(),
            Self::Tuple(fields) => fields.iter().any(Self::affine),
            Self::Record(fields) | Self::Table(fields, _) => {
                fields.iter().any(|(_, field)| field.affine())
            }
            Self::Matrix(element, _)
            | Self::Set(element)
            | Self::ExactSet(element, _)
            | Self::Option(element) => element.affine(),
            Self::Map(key, value) => key.affine() || value.affine(),
            _ => false,
        }
    }

    /// Nominal storage remains private even when a public container holds
    /// it. A signature or reified kind can name an opaque type without
    /// containing an instance of that type.
    pub fn has_nominal_payload(&self) -> bool {
        self.visit(false, &mut |kind| matches!(kind, Self::Nominal { .. }))
    }

    /// A wildcard in a pattern describes an addressable field. It cannot
    /// infer a different static kind at each iteration of the same loop.
    pub fn pattern_storage(mut self) -> Self {
        fn visit(k: &mut Kind) {
            match k {
                Kind::Any => *k = Kind::Dynamic,
                Kind::Tuple(fields) => fields.iter_mut().for_each(visit),
                Kind::Record(fields) | Kind::Table(fields, _) => {
                    fields.iter_mut().for_each(|(_, field)| visit(field));
                }
                Kind::Matrix(element, _)
                | Kind::Set(element)
                | Kind::ExactSet(element, _)
                | Kind::Option(element) => visit(element),
                Kind::Map(key, value) => {
                    visit(key);
                    visit(value);
                }
                _ => (),
            }
        }
        visit(&mut self);
        self
    }

    /// Dynamic storage retains the physical schema. Capabilities, ownership,
    /// unresolved kinds and private representations cannot be boxed as data.
    pub fn can_embed_dynamic(&self) -> bool {
        !self.any_kind(&mut |kind| match kind {
            Self::Bool
            | Self::String
            | Self::Atom(_)
            | Self::Enum { .. }
            | Self::Dynamic
            | Self::Index
            | Self::Id
            | Self::Option(_)
            | Self::Matrix(..)
            | Self::Set(_)
            | Self::ExactSet(..)
            | Self::Map(..)
            | Self::Table(..)
            | Self::Record(_)
            | Self::Tuple(_) => false,
            Self::Numeric(n) => !n.unit.is_scalar() || n.interval.is_some(),
            _ => true,
        })
    }

    /// Only kind and unit arguments need compile-time specialization.
    pub fn has_parameters(&self) -> bool {
        self.any_kind(&mut |kind| {
            matches!(kind, Kind::Parameter(_) | Kind::QuantityParameter { .. })
        })
    }

    pub fn has_temporal_contract(&self) -> bool {
        self.any_kind(&mut |kind| {
            matches!(kind,Kind::Function(sig) if
            !sig.guarantees.is_empty() || sig.inputs.iter().any(|p|!p.temporal.unrestricted()))
        })
    }

    fn any_kind(&self, test: &mut impl FnMut(&Kind) -> bool) -> bool {
        self.visit(true, test)
    }

    fn visit(&self, include_type_references: bool, test: &mut impl FnMut(&Kind) -> bool) -> bool {
        if test(self) {
            return true;
        }
        let mut recurse = |kind: &Kind| kind.visit(include_type_references, test);
        match self {
            Self::Nominal { args, .. } => args.iter().any(&mut recurse),
            Self::Tuple(fields) => fields.iter().any(&mut recurse),
            Self::Record(fields) | Self::Table(fields, _) => {
                fields.iter().any(|(_, field)| recurse(field))
            }
            Self::Matrix(element, _)
            | Self::Set(element)
            | Self::ExactSet(element, _)
            | Self::Option(element)
            | Self::Refinement(element, ..) => recurse(element),
            Self::Meta(element) if include_type_references => recurse(element),
            Self::Map(key, value) => recurse(key) || recurse(value),
            Self::Context(clauses) => clauses
                .iter()
                .filter_map(|c| c.payload.as_ref())
                .any(&mut recurse),
            Self::Function(sig) if include_type_references => {
                sig.inputs.iter().any(|p| recurse(&p.kind)) || recurse(&sig.result)
            }
            _ => false,
        }
    }

    fn concrete(self) -> Result<Self, String> {
        match self {
            Self::Unit(unit) => Ok(Self::Numeric(NumericKind::new(Repr::F64, unit)?)),
            Self::Dimension(_) => Err("expected a value kind, found a dimension".into()),
            kind => Ok(kind),
        }
    }
}

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum Formal {
    Kind(String),
    Size(String),
}

/// Normalized interface data. Constructor visibility belongs to the value namespace.
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindDeclaration {
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Contract::unrestricted")
    )]
    pub temporal: Contract,
    pub kind: Kind,
    origin: String,
    parameters: Vec<Formal>,
}

impl KindDeclaration {
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Check the declaration in its own size scope, including callback
    /// signatures that mention a formal size of the enclosing template.
    pub fn validate_sizes(&self) -> Result<(), String> {
        let mut names = BTreeSet::new();
        let mut bound = BTreeSet::new();
        for param in &self.parameters {
            let name = match param {
                Formal::Size(name) => {
                    bound.insert(name.clone());
                    name
                }
                Formal::Kind(name) => name,
            };
            if !names.insert(name.clone()) {
                return Err(format!("duplicate kind parameter '{name}'"));
            }
        }
        let body = match &self.kind {
            Kind::Nominal { origin, repr, .. } if *origin == self.origin => repr.as_ref(),
            kind => kind,
        };
        Kind::validate_sizes(&[body], &names, &mut bound, &BTreeSet::new())
    }

    /// Check a lowered family application without looking up a possibly
    /// shadowed name or granting access to the representation. Both the
    /// affine marker and the full specialized representation must agree.
    pub fn validate_nominal_instance(&self, actual: &Kind) -> Result<(), String> {
        let Kind::Nominal {
            origin,
            args,
            sizes,
            ..
        } = actual
        else {
            return Err("expected a nominal kind".into());
        };
        if !matches!(&self.kind, Kind::Nominal { origin: id, .. } if id == &self.origin)
            || origin != &self.origin
        {
            return Err(format!("invalid nominal declaration '{origin}'"));
        }
        let mut subst = Substitution::default();
        let mut kinds = args.iter();
        let mut widths = sizes.iter();
        let missing = || format!("invalid arguments for '{origin}'");
        for formal in &self.parameters {
            match formal {
                Formal::Kind(name) => {
                    let arg = kinds.next().ok_or_else(missing)?;
                    subst.kinds.insert(name.clone(), arg.clone());
                }
                Formal::Size(name) => {
                    let arg = widths.next().ok_or_else(missing)?;
                    subst.sizes.insert(name.clone(), arg.clone());
                }
            }
        }
        if kinds.next().is_some() || widths.next().is_some() || &subst.apply(&self.kind)? != actual
        {
            return Err(format!("invalid instance of '{origin}'"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Kinds {
    module: String,
    definitions: BTreeMap<String, KindDeclaration>,
    events: BTreeMap<String, Event>,
    // An unresolved declaration shadows the prelude throughout its module.
    // This is a compiler scope property, never part of a decoded kind.
    pending: BTreeSet<String>,
    unit_parameters: BTreeMap<String, Unit>,
}

impl Kinds {
    pub fn new(module: &str) -> Self {
        Self {
            module: module.into(),
            definitions: BTreeMap::new(),
            events: BTreeMap::new(),
            pending: BTreeSet::new(),
            unit_parameters: BTreeMap::new(),
        }
    }

    pub fn export(&self, name: &str) -> Result<KindDeclaration, String> {
        self.definitions
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown kind '{name}'"))
    }

    pub fn import(&mut self, name: &str, declaration: KindDeclaration) -> Result<(), String> {
        kind_identifier(name)?;
        if let Some(existing) = self.definitions.get(name) {
            if existing != &declaration {
                return Err(format!(
                    "conflicting kind '{name}' from {} and {}",
                    existing.origin, declaration.origin
                ));
            }
        } else {
            self.pending.remove(name);
            self.definitions.insert(name.to_owned(), declaration);
        }
        Ok(())
    }

    pub fn insert(&mut self, name: &str, kind: Kind) -> Result<(), String> {
        self.import(
            name,
            KindDeclaration {
                temporal: Contract::Any,
                kind,
                origin: format!("{}/{name}", self.module),
                parameters: vec![],
            },
        )
    }

    fn template(&self, name: &str, arity: usize) -> Result<&KindDeclaration, String> {
        let declaration = self
            .definitions
            .get(name)
            .ok_or_else(|| format!("unknown kind '{name}'"))?;
        if arity != declaration.parameters.len() {
            return Err(format!(
                "'{name}' expects {} kind or size arguments",
                declaration.parameters.len()
            ));
        }
        Ok(declaration)
    }

    /// Look up one name without fixing a unit's representation. A formatter
    /// candidate must see the same shadowing as a source occurrence.
    fn bare_kind(&self, name: &str) -> Result<Kind, String> {
        match name {
            "bool" => Ok(Kind::Bool),
            "string" => Ok(Kind::String),
            "1" => Ok(Kind::Unit(Unit::one())),
            _ if self.definitions.contains_key(name) => Ok(self.template(name, 0)?.kind.clone()),
            _ if self.unit_parameters.contains_key(name) => {
                Ok(Kind::Unit(Unit::base(&format!("*{name}"))))
            }
            _ if self.pending.contains(name) => Err(format!("unresolved local kind '{name}'")),
            "index" | "ix" => Ok(Kind::Index),
            "id" => Ok(Kind::Id),
            _ if let Some(repr) = Repr::parse(name) => Ok(Kind::Numeric(NumericKind::scalar(repr))),
            _ if let Some(unit) = Unit::builtin(name) => Ok(Kind::Unit(unit)),
            _ if let Some(dim) = dimension(name) => Ok(Kind::Dimension(dim)),
            _ => Err(format!("unknown kind '{name}'")),
        }
    }

    pub fn bind_parameters(&mut self, kind: &Kind) -> Result<(), String> {
        let mut result = Ok(());
        kind.any_kind(&mut |k| {
            match k {
                Kind::Parameter(name) if self.unit_parameters.contains_key(name) => {
                    result = Err(format!("'{name}' already binds a unit"));
                }
                Kind::Parameter(name) => result = self.insert(name, k.clone()),
                Kind::QuantityParameter { parameters, .. } => {
                    for (name, dimension) in parameters {
                        if self.definitions.contains_key(name) {
                            result = Err(format!("'{name}' already binds a kind"));
                            break;
                        }
                        if let Some(previous) =
                            self.unit_parameters.insert(name.clone(), dimension.clone())
                            && previous != *dimension
                        {
                            result = Err(format!(
                                "incompatible dimensions for unit parameter '{name}'"
                            ));
                        }
                    }
                }
                _ => {}
            }
            result.is_err()
        });
        result
    }

    pub fn lookup(&self, name: &str) -> Result<Kind, String> {
        let kind = self.parse(name, 0)?.concrete()?;
        kind.validate_callbacks(&BTreeSet::new())?;
        Ok(kind)
    }

    pub fn bind_event(&mut self, name: &str, event: Event) -> Result<(), String> {
        identifier(name)?;
        if self.events.get(name).is_some_and(|prior| prior != &event) {
            return Err(format!("ambiguous temporal producer {name}"));
        }
        self.events.insert(name.into(), event);
        Ok(())
    }

    /// Only a declared trigger can be carried across a module boundary.
    /// In particular, exporting a value named tick cannot export the fallback.
    pub fn bound_event(&self, name: &str) -> Option<&Event> {
        self.events.get(name)
    }

    pub fn event(&self, name: &str) -> Result<Event, String> {
        self.events
            .get(name)
            .cloned()
            .or_else(|| (name == "tick").then_some(Event::Tick))
            .ok_or_else(|| format!("unknown temporal producer {name}"))
    }

    pub fn position(&self, annotation: &str) -> Result<(Kind, Contract), String> {
        let source = parse::ascii(annotation);
        let (payload, temporal) = self.temporal_position(parse::kirby(&source)?)?;
        let kind = self.parse(payload, 0)?.concrete()?;
        kind.validate_callbacks(&BTreeSet::new())?;
        Ok((kind, temporal))
    }

    pub fn resolve(&self, annotation: &str) -> Result<Kind, String> {
        self.suffix(annotation)?.concrete()
    }

    pub fn suffix(&self, annotation: &str) -> Result<Kind, String> {
        let source = parse::ascii(annotation);
        let body = parse::kirby(&source)?;
        if !self.temporal_position(body)?.1.unrestricted() {
            return Err(
                "a temporal requirement belongs on a value position, not a literal or cast".into(),
            );
        }
        let kind = self.parse(body, 0)?;
        kind.validate_callbacks(&BTreeSet::new())?;
        Ok(kind)
    }

    pub fn parameter(&self, name: &str, annotation: &str) -> Result<Param, String> {
        let source = parse::ascii(annotation);
        let param = self.param(name, parse::kirby(&source)?, 0)?;
        param.kind.validate_callbacks(&BTreeSet::new())?;
        Ok(param)
    }

    /// Expand arguments once. The template already contains the identities its
    /// author saw, even if the importing module shadows all of their spellings.
    fn instantiate(&self, name: &str, args: &[&str], depth: usize) -> Result<Kind, String> {
        let declaration = self.template(name, args.len())?;
        let mut bindings = Substitution::default();
        for (param, arg) in declaration.parameters.iter().zip(args) {
            match param {
                Formal::Kind(key) => {
                    let kind = self.parse(arg, depth).map_err(|error| {
                        if matches!(Size::parse(arg), Ok(Size::Fixed(_))) {
                            format!("expected a kind, found size '{arg}'")
                        } else {
                            error
                        }
                    })?;
                    bindings.kinds.insert(key.clone(), kind.concrete()?);
                }
                Formal::Size(key) => {
                    if matches!(*arg, "bool" | "string")
                        || Repr::parse(arg).is_some()
                        || self.definitions.contains_key(*arg)
                    {
                        return Err(format!("expected a size, found kind '{arg}'"));
                    }
                    bindings.sizes.insert(key.clone(), Size::parse(arg)?);
                }
            }
        }
        if args.is_empty() {
            Ok(declaration.kind.clone())
        } else {
            bindings.apply(&declaration.kind)
        }
    }

    fn declaration_head(left: &str) -> Result<(&str, Vec<&str>, bool), String> {
        let target = parse::kirby(left)?;
        let affine = target.ends_with('!');
        let (name, args) = parse::application(target.strip_suffix('!').unwrap_or(target))?;
        kind_identifier(name)?;
        Ok((name, args, affine))
    }

    /// Reserve all local names before expanding any body. The module
    /// collector owns the declaration locations and duplicate diagnostics.
    pub fn reserve_declaration(&mut self, lhs: &str) -> Result<String, String> {
        let left = parse::ascii(lhs);
        let (name, _, _) = Self::declaration_head(&left)?;
        self.reserve_name(name);
        Ok(name.to_owned())
    }

    /// Retained declarations such as enums already supply a validated name.
    pub fn reserve_name(&mut self, name: &str) {
        self.pending.insert(name.to_owned());
    }

    /// Define a kind using either a transparent alias (:=) or a declaration (::=).
    pub fn declare(&mut self, lhs: &str, rhs: &str, nominal: bool) -> Result<(), String> {
        let (left, right) = (parse::ascii(lhs), parse::ascii(rhs));
        let (name, args, affine) = Self::declaration_head(&left)?;
        if self.definitions.contains_key(name)
            || Repr::parse(name).is_some()
            || matches!(name, "bool" | "string")
        {
            return Err(format!("duplicate kind '{name}'"));
        }
        let origin = format!("{}/{name}", self.module);
        let mut scope = self.clone();
        // A standalone declaration also shadows its own fallback. Perform
        // this in the local scope so a failed declaration is transactional.
        scope.pending.insert(name.to_owned());
        let mut parameters = Vec::new();
        let (mut kinds, mut sizes) = (vec![], vec![]);
        for arg in args {
            let (formal, key) = if let Some(var) = arg.strip_prefix('*') {
                let kind = Kind::Parameter(var.into());
                scope.definitions.remove(var);
                scope.insert(var, kind.clone())?;
                kinds.push(kind);
                (Formal::Kind(var.into()), var)
            } else if let Some(var) = arg.strip_suffix("<u64>") {
                sizes.push(Size::Name(var.into()));
                (Formal::Size(var.into()), var)
            } else {
                return Err(format!("expected *T or n<u64>, found '{arg}'"));
            };
            kind_identifier(key)?;
            parameters.push(formal);
        }
        let mut temporal = Contract::Any;
        let definition = if right.starts_with('<') {
            let body = parse::kirby(&right)?;
            if nominal && body == "dimension" {
                let id = match name {
                    "length" | "time" | "mass" | "temperature" | "current" | "amount"
                    | "luminous-intensity" => name,
                    _ => &origin,
                };
                Kind::Dimension(Unit::base(id))
            } else if nominal && body.starts_with("unit(") {
                let (_, args) = parse::application(body)?;
                let [dim] = args.as_slice() else {
                    return Err("unit requires one dimension".into());
                };
                let Kind::Dimension(dimension) = scope.parse(dim, 0)? else {
                    return Err(format!("'{dim}' is not a dimension"));
                };
                if self.definitions.values().any(
                    |decl| matches!(&decl.kind, Kind::Unit(existing) if existing == &dimension),
                ) {
                    return Err(format!("competing reference unit for '{dim}'"));
                }
                Kind::Unit(dimension)
            } else {
                let (payload, contract) = scope.temporal_position(body)?;
                temporal = contract;
                let kind = scope.parse(payload, 0)?;
                if nominal {
                    Kind::Nominal {
                        origin: origin.clone(),
                        args: kinds,
                        sizes,
                        repr: Box::new(kind.concrete()?),
                        affine,
                    }
                } else {
                    kind
                }
            }
        } else if nominal {
            let (factor, unit) = parse::annotated(&right)?;
            let Kind::Unit(unit) = scope.parse(unit, 0)? else {
                return Err("a scale requires a unit".into());
            };
            Kind::Unit(unit.scaled(factor)?)
        } else {
            return Err(format!("expected a kirby in definition of '{name}'"));
        };
        if affine && !matches!(definition, Kind::Nominal { .. }) {
            return Err("only a nominal data declaration may introduce affinity".into());
        }
        let declaration = KindDeclaration {
            temporal,
            kind: definition,
            origin,
            parameters,
        };
        declaration
            .validate_sizes()
            .map_err(|e| format!("{e} in '{name}'"))?;
        self.import(name, declaration)
    }
}

pub fn identifier(name: &str) -> Result<(), String> {
    if let Some((receiver, member)) = name.split_once('_') {
        return Err(format!(
            "Use {} for a name. In an expression, {name} projects {member} from {receiver}.",
            name.replace('_', "-")
        ));
    }
    if !name.starts_with(char::is_alphabetic) || name.contains(char::is_whitespace) {
        return Err(format!("invalid identifier {name:?}"));
    }
    Ok(())
}

fn kind_identifier(name: &str) -> Result<(), String> {
    if name.contains('_') {
        return Err(format!(
            "'_' is not allowed in '{name}', use '{}'",
            name.replace('_', "-")
        ));
    }
    if !name.starts_with(char::is_alphabetic)
        || name.contains(|c: char| c.is_whitespace() || "@!<>[]{}(),:=?*".contains(c))
    {
        return Err(format!("invalid identifier '{name}'"));
    }
    Ok(())
}

fn dimension(name: &str) -> Option<Unit> {
    matches!(
        name,
        "length" | "time" | "mass" | "temperature" | "current" | "amount" | "luminous-intensity"
    )
    .then(|| Unit::base(name))
}

#[cfg(test)]
mod tests;
