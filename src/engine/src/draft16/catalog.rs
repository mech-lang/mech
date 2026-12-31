//! Translate concrete Platform arguments to the existing catalog solver.
//! Only dimensionless ordinary values cross a storage-only signature. A
//! nominal payload, owner or quantity cannot be exposed by erasing its kind.
use super::instruction::CheckedCatalog;
use super::*;
use mech_core::{
    BuiltinScalarKind, DimensionExpr, DimensionLifetime, DimensionParameterDeclaration,
    DimensionParameterId, DimensionParameterOrigin, ExternalInteraction, FunctionCatalog,
    FunctionExport, FunctionExposure, KindExpr, OperationId, ResolvedOutputSchemaRule,
    ResolvedOverload, ResolvedType,
};

pub(super) type Selection = (ResolvedOverload, ResolvedOutputSchemaRule);

/// A configured call retains its exact export. A standalone document can
/// check a canonical name against a maintained declaration, but this grants
/// no import rights when a distribution is supplied later.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CatalogBinding {
    Export(FunctionExport),
    /// Some installed set primitives are reachable only through syntax.
    InternalOperator(FunctionExport),
    Operator(&'static str),
    Standalone(&'static FunctionExport),
    /// A single expression or definition has no enclosing module exports.
    Isolated(String, crate::SourceSemanticAnchor),
}

impl CatalogBinding {
    pub(super) fn operator(name: &'static str, catalog: Option<&FunctionCatalog>) -> Result<Self> {
        let primitive = Self::Operator(name);
        let Some(catalog) = crate::source_semantics::operator_catalog(catalog, name) else {
            return Ok(primitive);
        };
        primitive
            .resolve(catalog)
            .cloned()
            .map(|export| match export.exposure {
                FunctionExposure::Internal => Self::InternalOperator(export),
                _ => Self::Export(export),
            })
            .ok_or_else(|| format!("missing catalog operator {name}"))
    }

    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Export(export) | Self::InternalOperator(export) => &export.canonical_name,
            Self::Operator(name) => name,
            Self::Standalone(export) => &export.canonical_name,
            Self::Isolated(name, _) => name,
        }
    }

    pub(super) fn accepts(&self, export: &FunctionExport) -> bool {
        use mech_syntax::document::CanonicalOperator::{
            ElementOf, NotElementOf, ProperSuperset, StrictEqual, StrictNotEqual,
            SymmetricDifference,
        };
        let internal = export.exposure == FunctionExposure::Internal;
        // These primitives have syntax but no callable prelude name.
        if internal
            && ![
                ElementOf,
                NotElementOf,
                ProperSuperset,
                SymmetricDifference,
                StrictEqual,
                StrictNotEqual,
            ]
            .into_iter()
            .any(|op| crate::source_semantics::catalog_operator(op) == Some(self.name()))
        {
            return false;
        }
        export.operation == OperationId::from_name(self.name())
            && match self {
                Self::Export(selected) => !internal && selected == export,
                Self::InternalOperator(selected) => internal && selected == export,
                Self::Operator(name) => export.canonical_name == *name,
                Self::Standalone(_) | Self::Isolated(..) => false,
            }
    }

    pub(super) fn matches_operator(&self, expected: &str, host: Option<&FunctionCatalog>) -> bool {
        let deferred = matches!(self, Self::Operator(_));
        self.name() == expected
            && deferred == crate::source_semantics::operator_catalog(host, expected).is_none()
            && self.available(host)
    }

    pub(crate) fn available(&self, catalog: Option<&FunctionCatalog>) -> bool {
        match catalog {
            Some(host)
                if matches!(self, Self::Operator(_))
                    && crate::source_semantics::operator_catalog(Some(host), self.name())
                        .is_none() =>
            {
                true
            }
            Some(host) => self.resolve(host).is_some(),
            None => match self {
                // The verifier checks the exact operator against the source token.
                Self::Operator(_) | Self::Standalone(_) | Self::Isolated(..) => true,
                Self::Export(export) => {
                    crate::source_semantics::CatalogScope::language_export(export)
                }
                Self::InternalOperator(_) => false,
            },
        }
    }

    pub(crate) fn resolve<'a>(&self, catalog: &'a FunctionCatalog) -> Option<&'a FunctionExport> {
        catalog
            .exports_for_operation(OperationId::from_name(self.name()))
            .iter()
            .find(|export| self.accepts(export))
    }
}

/// Postfix transpose is a token on the retained factor. Prefix and
/// infix operators have their own grammar nodes.
#[derive(Clone, Copy)]
pub(super) enum CatalogOperator {
    Symbol(mech_syntax::document::CanonicalOperator),
    Transpose,
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MapMembership {
    Present,
    Absent,
}

impl CatalogOperator {
    /// Map membership binds (key, map) to (map, key). Only absence
    /// composes a Boolean negation with the checked lookup.
    pub(super) fn map_membership(self, right: &Kind) -> Option<MapMembership> {
        use mech_syntax::document::CanonicalOperator::{ElementOf, NotElementOf};
        match (self, right) {
            (Self::Symbol(ElementOf), Kind::Map(..)) => Some(MapMembership::Present),
            (Self::Symbol(NotElementOf), Kind::Map(..)) => Some(MapMembership::Absent),
            _ => None,
        }
    }

    /// Only syntax with a type-valued right operand can name an interval
    /// predicate. Never grant a callable name or reinterpret a set key.
    pub(super) fn membership(
        self,
        right: &Kind,
    ) -> Option<crate::source_semantics::IntervalMembership> {
        let (Self::Symbol(op), Kind::Meta(domain)) = (self, right) else {
            return None;
        };
        let Kind::Numeric(number) = domain.as_ref() else {
            return None;
        };
        if !number.unit.is_scalar() {
            return None;
        }
        let base = number.repr.builtin()?.schema_body();
        let interval = number.interval.as_ref()?.as_interval(&base)?;
        crate::source_semantics::IntervalMembership::select(op, interval)
    }
}

pub(super) fn operator_name<'a>(
    op: CatalogOperator,
    mut inputs: impl Iterator<Item = &'a Kind>,
) -> &'static str {
    let op = match op {
        CatalogOperator::Symbol(op) => op,
        CatalogOperator::Transpose => return crate::source_semantics::TRANSPOSE_OPERATOR,
        CatalogOperator::Horizontal => return crate::source_semantics::HORIZONTAL_CONCAT,
        CatalogOperator::Vertical => return crate::source_semantics::VERTICAL_CONCAT,
    };
    let words = inputs.all(|k| k == &Kind::Numeric(NumericKind::scalar(Repr::U64)));
    crate::source_semantics::logic_operator(op, words)
        .unwrap_or_else(|| crate::source_semantics::checked_operator_name(op))
}

/// Only an explicit promotion relation shared by every applicable
/// overload can give an open scalar its peer's lane representation.
fn promotion_peer<'a>(
    declaration: &mech_core::FunctionTypeDeclaration,
    args: &'a [(usize, &'a Value)],
) -> Option<&'a NumericKind> {
    use mech_core::{InputKindScheme, KindConstraint};
    let [(_, a), (_, b)] = args else {
        return None;
    };
    let peer = match (&a.kind, &b.kind) {
        (Kind::Any, k) | (k, Kind::Any) => k,
        _ => return None,
    };
    let Kind::Numeric(n) = (match peer {
        Kind::Matrix(element, _) => element.as_ref(),
        k => k,
    }) else {
        return None;
    };
    fn lane(k: &KindExpr) -> &KindExpr {
        if let KindExpr::Matrix { element, .. } = k {
            element
        } else {
            k
        }
    }
    let mut seen = false;
    for overload in declaration
        .overloads
        .iter()
        .filter(|o| crate::function::value_overload_accepts_arity(o, 2))
    {
        let InputKindScheme::Fixed(inputs) = overload.scheme.inputs() else {
            return None;
        };
        if !overload.scheme.constraints().iter().any(|c| {
            matches!(c, KindConstraint::Promotes { left, right, .. }
                if left == lane(&inputs[0]) && right == lane(&inputs[1]))
        }) {
            return None;
        }
        seen = true;
    }
    seen.then_some(n)
}

pub(super) fn argument(value: &Value) -> Result<ResolvedType> {
    contextual_argument(value, None, false)
}

fn contextual_argument(
    value: &Value,
    peer: Option<&NumericKind>,
    closed: bool,
) -> Result<ResolvedType> {
    match &value.kind {
        Kind::Any => project(
            &Kind::Numeric(
                value
                    .number()
                    .ok_or("unresolved catalog argument")?
                    .resolved_kind(peer)?,
            ),
            false,
        ),
        // Set operations bind their key type, including any refinements.
        // The scalar keys deduplicated in set_data have a known count
        // only for a closed expression. Never freeze a mutable initializer.
        Kind::ExactSet(..) => declared_type(&value.kind),
        Kind::Set(element)
            if matches!(
                element.as_ref(),
                Kind::Numeric(_) | Kind::Bool | Kind::String
            ) =>
        {
            if closed && let Some(keys) = value.items() {
                let key = declared_type(element)?;
                ResolvedType::new(
                    KindExpr::Set {
                        element: Box::new(key.kind().clone()),
                        cardinality: DimensionExpr::Constant(keys.len() as u64),
                    },
                    Box::new([]),
                )
                .map_err(|e| e.to_string())
            } else {
                declared_type(&value.kind)
            }
        }
        k => project(k, false),
    }
}

/// Catalog dispatch uses the integer representation. A declared payload
/// also has to carry the allowed interval through storage and decoding.
pub(crate) fn declared_type(kind: &Kind) -> Result<ResolvedType> {
    project(kind, true)
}

fn project(kind: &Kind, keep_intervals: bool) -> Result<ResolvedType> {
    fn open_extent(dims: &mut Vec<DimensionParameterDeclaration>) -> Result<DimensionExpr> {
        let id =
            DimensionParameterId::new(u32::try_from(dims.len()).map_err(|_| "too many open axes")?);
        dims.push(DimensionParameterDeclaration {
            id,
            origin: DimensionParameterOrigin::Inferred,
            lifetime: DimensionLifetime::Turn,
            lower_bound: DimensionExpr::Constant(0),
            upper_bound: None,
        });
        Ok(DimensionExpr::Parameter(id))
    }
    fn lower(
        k: &Kind,
        dims: &mut Vec<DimensionParameterDeclaration>,
        keep_intervals: bool,
    ) -> Result<KindExpr> {
        let mut child = |k| lower(k, dims, keep_intervals);
        match k {
            Kind::String => Ok(BuiltinScalarKind::String.kind_expr()),
            Kind::Bool => Ok(BuiltinScalarKind::Bool.kind_expr()),
            Kind::Index => Ok(KindExpr::Index),
            Kind::Id => Ok(KindExpr::Id),
            Kind::Dynamic => Ok(KindExpr::Wildcard),
            Kind::Enum { key, .. } => Ok(KindExpr::Enum(*key)),
            Kind::Atom(key) => Ok(KindExpr::Atom(*key)),
            Kind::Record(fields) | Kind::Table(fields, _) => {
                let members = fields
                    .iter()
                    .map(|(name, kind)| {
                        Ok(mech_core::KindField {
                            name: name.clone(),
                            kind: child(kind)?,
                        })
                    })
                    .collect::<Result<_>>()?;
                Ok(match k {
                    Kind::Table(_, rows) => KindExpr::Table {
                        columns: members,
                        rows: match rows {
                            Size::Fixed(n) => DimensionExpr::Constant(*n),
                            _ => open_extent(dims)?,
                        },
                    },
                    _ => KindExpr::Record(members),
                })
            }
            Kind::Numeric(n) if !n.unit.is_scalar() => Err("incompatible dimensions".into()),
            Kind::Numeric(n) if keep_intervals && n.interval.is_some() => {
                let base = n
                    .repr
                    .builtin()
                    .ok_or("expected an integer representation")?;
                n.interval
                    .as_ref()
                    .and_then(|b| b.as_interval(&base.schema_body()))
                    .map(KindExpr::IntegerInterval)
                    .ok_or_else(|| "invalid integer interval".into())
            }
            Kind::Numeric(n) => n
                .repr
                .builtin()
                .map(|b| b.kind_expr())
                .ok_or_else(|| "expected a built-in scalar".into()),
            Kind::Matrix(cell, axes) => {
                let element = Box::new(child(cell)?);
                // Platform [T] leaves the two matrix axes open independently.
                // A zero-axis schema would make an alias differ from its expansion.
                let axes = if axes.is_empty() {
                    &[Size::Any, Size::Any][..]
                } else {
                    axes.as_slice()
                };
                let mut dimensions = Vec::with_capacity(axes.len());
                for extent in axes {
                    match extent {
                        Size::Fixed(n) => dimensions.push(DimensionExpr::Constant(*n)),
                        _ => dimensions.push(open_extent(dims)?),
                    }
                }
                Ok(KindExpr::Matrix {
                    element,
                    dimensions: dimensions.into_boxed_slice(),
                })
            }
            Kind::Tuple(fields) => Ok(KindExpr::Tuple(
                fields.iter().map(child).collect::<Result<_>>()?,
            )),
            Kind::Set(cell) => Ok(KindExpr::Set {
                element: Box::new(child(cell)?),
                cardinality: open_extent(dims)?,
            }),
            Kind::ExactSet(cell, n) => Ok(KindExpr::Set {
                element: Box::new(child(cell)?),
                cardinality: DimensionExpr::Constant(*n),
            }),
            Kind::Map(k, v) => Ok(KindExpr::Map {
                key: Box::new(child(k)?),
                value: Box::new(child(v)?),
                cardinality: open_extent(dims)?,
            }),
            Kind::Option(cell) => Ok(KindExpr::Option(Box::new(child(cell)?))),
            _ => Err(format!("incompatible catalog argument {k:?}")),
        }
    }
    let mut dims = Vec::new();
    let expr = lower(kind, &mut dims, keep_intervals)?;
    ResolvedType::new(expr, dims.into_boxed_slice()).map_err(|e| e.to_string())
}

pub(crate) fn platform_kind(expr: &KindExpr) -> Result<Kind> {
    // Resolved call ports can carry counts derived from closed operands.
    // Keep that evidence in the overload, separate from declared storage.
    projected_kind(expr, false)
}

/// Derive the checker's view of a host schema. Imported enums carry
/// their complete declaration, which a storage signature cannot reconstruct.
pub(crate) fn input_kind(schema: &mech_core::SchemaDraft, allow_enum: bool) -> Result<Kind> {
    let ty = ResolvedType::from_schema_body(&schema.body, &schema.dimension_parameters)
        .map_err(|error| error.to_string())?;
    if allow_enum && matches!(schema.body, mech_core::SchemaBody::Enum { .. }) {
        return Kind::tag_kind(&schema.body).ok_or_else(|| "invalid enum port".to_owned());
    }
    storage_kind(ty.kind())
}

pub(crate) fn storage_kind(expr: &KindExpr) -> Result<Kind> {
    projected_kind(expr, true)
}

fn projected_kind(expr: &KindExpr, storage: bool) -> Result<Kind> {
    let child = |k| projected_kind(k, storage);
    match expr {
        KindExpr::Index => Ok(Kind::Index),
        KindExpr::Id => Ok(Kind::Id),
        KindExpr::Wildcard => Ok(Kind::Dynamic),
        KindExpr::TypeOf(inner) => Ok(Kind::Meta(Box::new(child(inner)?))),
        KindExpr::Enum(key) if *key == mech_core::sort_order_key() => {
            Kind::tag_kind(&mech_core::sort_order_schema())
                .ok_or_else(|| "invalid sort order schema".into())
        }
        KindExpr::Atom(key) => Ok(Kind::Atom(*key)),
        KindExpr::Record(fields)
        | KindExpr::Table {
            columns: fields, ..
        } => {
            let members = fields
                .iter()
                .map(|field| Ok((field.name.clone(), child(&field.kind)?)))
                .collect::<Result<_>>()?;
            Ok(match expr {
                KindExpr::Table { rows, .. } => Kind::Table(
                    members,
                    match rows {
                        DimensionExpr::Constant(n) => Size::Fixed(*n),
                        DimensionExpr::Parameter(_) => Size::Any,
                        _ => return Err("unresolved table row count".into()),
                    },
                ),
                _ => Kind::Record(members),
            })
        }
        KindExpr::IntegerInterval(interval) => {
            let repr = BuiltinScalarKind::from_schema_body(&interval.base_body())
                .and_then(Repr::from_builtin)
                .ok_or("invalid interval representation")?;
            let mut number = NumericKind::scalar(repr);
            number.interval = Some(mech_core::type_system::quantity::Bounds::from_interval(
                *interval,
            ));
            number.validate()?;
            Ok(Kind::Numeric(number))
        }
        KindExpr::Named(id) => {
            let scalar = BuiltinScalarKind::from_kind_id(*id).ok_or("unknown catalog scalar")?;
            Ok(match scalar {
                BuiltinScalarKind::Bool => Kind::Bool,
                BuiltinScalarKind::String => Kind::String,
                s => Kind::Numeric(NumericKind::scalar(
                    Repr::from_builtin(s).ok_or("unavailable scalar representation")?,
                )),
            })
        }
        KindExpr::Matrix {
            element,
            dimensions,
        } => {
            let axes = dimensions
                .iter()
                .map(|axis| match axis {
                    DimensionExpr::Constant(n) => Ok(Size::Fixed(*n)),
                    DimensionExpr::Hole => Err("unresolved catalog axis expression"),
                    // ResolvedType normalizes constant expressions. Retain
                    // the full live expression in the resolved port used
                    // for emission, including sums of independent widths.
                    _ => Ok(Size::Any),
                })
                .collect::<std::result::Result<_, _>>()?;
            Ok(Kind::Matrix(Box::new(child(element)?), axes))
        }
        KindExpr::Tuple(fields) => Ok(Kind::Tuple(
            fields.iter().map(child).collect::<Result<_>>()?,
        )),
        KindExpr::Set {
            element,
            cardinality,
        } => {
            let key = Box::new(child(element)?);
            match cardinality {
                DimensionExpr::Constant(n) if storage => Ok(Kind::ExactSet(key, *n)),
                _ => Ok(Kind::Set(key)),
            }
        }
        KindExpr::Map { key, value, .. } => {
            Ok(Kind::Map(Box::new(child(key)?), Box::new(child(value)?)))
        }
        KindExpr::Option(inner) => Ok(Kind::Option(Box::new(child(inner)?))),
        _ => Err(format!("unavailable catalog representation for {expr:?}")),
    }
}

/// The declaration used for argument context also owns overload selection.
pub(super) struct DeclaredOperation {
    pub binding: CatalogBinding,
    pub declaration: mech_core::FunctionTypeDeclaration,
}

impl Module {
    pub(super) fn isolated_root(&self) -> Option<crate::SourceSemanticAnchor> {
        use mech_syntax::document::SyntaxKind;
        (self.open_document
            && self.catalog.distribution.is_none()
            && self.builtins.is_empty()
            && matches!(
                self.source.kind(),
                SyntaxKind::Expression | SyntaxKind::VariableDefine
            ))
        .then(|| crate::SourceSemanticAnchor::for_node(&self.source))
    }

    pub(super) fn catalog_operation(&self, name: &str) -> CheckResult<Option<DeclaredOperation>> {
        if let Some(export) = self
            .builtins
            .get(name)
            .or_else(|| self.catalog.prelude(name))
        {
            return self
                .declared_operation(CatalogBinding::Export(export.clone()))
                .map(Some);
        }
        if let Some(export) = self.catalog.standalone(name, &self.builtins) {
            return self
                .declared_operation(CatalogBinding::Standalone(export))
                .map(Some);
        }
        if name.contains('/')
            && let Some(root) = self.isolated_root()
            && let Some((name, declaration)) = crate::source_semantics::isolated_declaration(name)
        {
            return Ok(Some(DeclaredOperation {
                binding: CatalogBinding::Isolated(name, root),
                declaration,
            }));
        }
        Ok(None)
    }

    pub(super) fn declared_operation(
        &self,
        binding: CatalogBinding,
    ) -> CheckResult<DeclaredOperation> {
        let name = binding.name();
        let host =
            crate::source_semantics::operator_catalog(self.catalog.distribution.as_deref(), name);
        let declaration = crate::source_semantics::exported_type(host, name)
            .ok_or_else(|| format!("missing type declaration for {name}"))?;
        Ok(DeclaredOperation {
            binding,
            declaration,
        })
    }

    pub(super) fn select_call(
        &self,
        binding: CatalogBinding,
        args: &[Value],
        projection: Option<Selection>,
        syntax: Option<&mech_syntax::document::SyntaxNode>,
    ) -> CheckResult<(Signature, Arc<CheckedCatalog>)> {
        self.select_catalog_call(
            self.declared_operation(binding)?,
            args,
            projection,
            None,
            syntax,
            &Default::default(),
            |_| false,
            |_| false,
        )
        .map(|(signature, selected, _, _)| (signature, selected))
    }

    pub(super) fn select_catalog_call(
        &self,
        DeclaredOperation {
            binding,
            declaration,
        }: DeclaredOperation,
        args: &[Value],
        projection: Option<Selection>,
        expected: Option<&Kind>,
        syntax: Option<&mech_syntax::document::SyntaxNode>,
        layout: &instruction::CallLayout,
        closed: impl Fn(usize) -> bool,
        integer_grid: impl Fn(usize) -> bool,
    ) -> CheckResult<(
        Signature,
        Arc<CheckedCatalog>,
        crate::source_semantics::ArgumentOrder,
        Option<usize>,
    )> {
        let name = binding.name();
        let host =
            crate::source_semantics::operator_catalog(self.catalog.distribution.as_deref(), name);
        // Bind references for overload selection. The actual arguments remain
        // in evaluation order until their conversions have succeeded.
        let (mut order, parameters) =
            crate::source_semantics::ArgumentOrder::catalog(name, &declaration, &layout.names)
                .map_err(|(code, message)| CheckError::new(code, message))?;
        order.evaluate_first(args.len(), layout.first);
        let arguments = order.bind(args.iter().enumerate().collect::<Vec<_>>());
        let args = arguments.as_slice();
        // A closed selection refines both result axes. Keep the solver's
        // live dimensions if either witness must come from the executing
        // node. A known invalid count still fails before lane promotion.
        let combination_axes = if name == "combinatorics/n-choose-k"
            && let [(_, source), (position, count)] = args
            && let Kind::Matrix(_, axes) = &source.kind
            && let Some(selection) = count.number()
            && selection.is_known()
            && closed(*position)
        {
            let k = selection
                .as_u64()
                .and_then(|k| usize::try_from(k).ok())
                .filter(|k| *k > 0)
                .ok_or("expected a positive integer selection")?;
            if let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice() {
                let n = h
                    .checked_mul(*w)
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or("input extent overflow")?;
                if k > n {
                    return Err("expected a positive selection no larger than the input".into());
                }
                let width = crate::combinations::checked_combination_count(n, k)
                    .filter(|w| w.checked_mul(k).is_some())
                    .ok_or("combination extent overflow")?;
                Some(vec![Size::Fixed(k as u64), Size::Fixed(width as u64)])
            } else {
                None
            }
        } else {
            None
        };
        let mut ordinal_input = None;
        let (mut overload, rule) = if let Some(resolved) = projection {
            resolved
        } else {
            let peer = promotion_peer(&declaration, args);
            let mut inputs = args
                .iter()
                .enumerate()
                .map(|(i, (source, arg))| {
                    // An explicit suffix or a bound value already owns its
                    // representation. Context only fills an open magnitude.
                    let formal = if arg.kind == Kind::Any {
                        crate::source_semantics::declared_call_parameter(
                            &declaration,
                            args.len(),
                            i,
                        )
                        .and_then(|kind| match kind {
                            KindExpr::Option(payload) => platform_kind(payload).ok(),
                            other => platform_kind(other).ok(),
                        })
                    } else {
                        None
                    };
                    contextual_argument(
                        arg,
                        formal.as_ref().and_then(eval::numeric).or(peer),
                        matches!(arg.kind, Kind::Set(_)) && closed(*source),
                    )
                    .map_err(|e| {
                        CheckError::new(
                            "source-semantics/incompatible-call-kind",
                            format!("argument {} of {name}: {e}", i + 1),
                        )
                    })
                })
                .collect::<CheckResult<Vec<_>>>()?;
            // An unsigned selection count can supply the ordinal context
            // to an integer grid, including a filtered one. Change only the
            // overload input. The checked argument still owns its conversion.
            if name == "combinatorics/n-choose-k"
                && let [(position, source), (_, count)] = args
                && let Kind::Matrix(element, axes) = &source.kind
                && **element == Kind::Numeric(NumericKind::scalar(Repr::F64))
                && count.kind == Kind::Numeric(NumericKind::scalar(Repr::U64))
                && integer_grid(*position)
            {
                ordinal_input = Some(*position);
                inputs[0] = argument(&Value::unknown(&Kind::Matrix(
                    Box::new(count.kind.clone()),
                    axes.clone(),
                )))?;
            }
            // Project both original values first, so a unit or a nominal
            // key cannot be erased by substituting its peer. Only the
            // overload sees the widened type. The call still records the
            // original input kinds and emits their checked stores.
            if let ([(_, left), (_, right)], Some(syntax)) = (args, syntax)
                && let Some((fixed, open)) = crate::source_semantics::checked_row_set_peer(
                    name,
                    &left.kind,
                    &right.kind,
                    syntax,
                )
            {
                inputs[fixed] = inputs[open].clone();
            }
            // A zero-argument map constructor has no operand from which
            // to infer its two type parameters. The declared destination
            // constrains the same overload solver used by other calls.
            let output = match (name, inputs.as_slice(), expected) {
                ("map/new", [], Some(map @ Kind::Map(..))) => Some(declared_type(map)?),
                _ => None,
            };
            crate::function::resolve_value_call(
                name,
                &declaration,
                &inputs,
                output.as_ref().map(std::slice::from_ref),
            )
            .map_err(|e| CheckError::new(e.code(), e.message(name)))?
        };
        let [result] = overload.outputs.as_ref() else {
            return Err(format!("expected one result from {name}").into());
        };
        let matrix = matches!(result.kind(), KindExpr::Matrix { .. });
        let contract = crate::source_semantics::exported_contract(host, name, args.len(), matrix)
            .ok_or_else(|| format!("missing operation contract for {name}"))?;
        if contract.interaction != ExternalInteraction::Pure {
            return Err(format!("catalog call {name} needs explicit provider authority").into());
        }
        let mut result = platform_kind(result.kind())?;
        // A live projection still has to convert every selected lane
        // before it can witness the result shape. An already represented
        // matrix needs only its declared input axes and the closed count.
        if let (Some(axes), Kind::Matrix(_, result_axes)) = (combination_axes, &mut result)
            && ordinal_input.is_none_or(closed)
        {
            *result_axes = axes;
            overload.outputs[0] = argument(&Value::unknown(&result))?;
        }
        let signature = Signature {
            guarantees: Vec::new(),
            inputs: overload
                .conversions
                .iter()
                .enumerate()
                .map(|(index, c)| {
                    Ok(Param {
                        temporal: Default::default(),
                        name: parameters.get(index).cloned(),
                        kind: platform_kind(c.target.kind())?,
                        consume: false,
                    })
                })
                .collect::<Result<Vec<_>>>()?,
            result: Box::new(result),
            writes: Some(0),
        };
        Ok((
            signature,
            Arc::new(CheckedCatalog {
                negation: None,
                binding,
                rule,
                declaration,
                contract,
                overload,
            }),
            order,
            ordinal_input,
        ))
    }
}
