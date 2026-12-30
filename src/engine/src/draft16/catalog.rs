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

/// A standalone operator checks its maintained scheme and contract before
/// a distribution exists. A named call or a configured operator additionally
/// retains its exact export, including its original exposure and alias.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CatalogBinding {
    Export(FunctionExport),
    /// Some installed set primitives are reachable only through syntax.
    InternalOperator(FunctionExport),
    Operator(&'static str),
}

impl CatalogBinding {
    pub(super) fn operator(name: &'static str, catalog: Option<&FunctionCatalog>) -> Result<Self> {
        let primitive = Self::Operator(name);
        let Some(catalog) = catalog else {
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
        }
    }

    pub(super) fn accepts(&self, export: &FunctionExport) -> bool {
        use mech_syntax::document::CanonicalOperator::{
            ElementOf, NotElementOf, ProperSuperset, SymmetricDifference,
        };
        let internal = export.exposure == FunctionExposure::Internal;
        // These set primitives have syntax but no callable prelude name.
        if internal
            && ![ElementOf, NotElementOf, ProperSuperset, SymmetricDifference]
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
            }
    }

    pub(crate) fn resolve<'a>(&self, catalog: &'a FunctionCatalog) -> Option<&'a FunctionExport> {
        catalog
            .exports_for_operation(OperationId::from_name(self.name()))
            .iter()
            .find(|export| self.accepts(export))
    }
}

pub(super) fn operator_name<'a>(
    op: mech_syntax::document::CanonicalOperator,
    mut inputs: impl Iterator<Item = &'a Kind>,
) -> &'static str {
    let words = inputs.all(|k| k == &Kind::Numeric(NumericKind::scalar(Repr::U64)));
    crate::source_semantics::logic_operator(op, words)
        .or_else(|| crate::source_semantics::catalog_operator(op))
        .expect("catalog operator")
}

pub(super) fn argument(value: &Value) -> Result<ResolvedType> {
    match &value.kind {
        Kind::Any => project(
            &Kind::Numeric(
                value
                    .number()
                    .ok_or("unresolved catalog argument")?
                    .resolved_kind(None)?,
            ),
            false,
        ),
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
    match expr {
        KindExpr::Index => Ok(Kind::Index),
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
                    DimensionExpr::Parameter(_) => Ok(Size::Any),
                    _ => Err("unresolved catalog axis expression"),
                })
                .collect::<std::result::Result<_, _>>()?;
            Ok(Kind::Matrix(Box::new(platform_kind(element)?), axes))
        }
        KindExpr::Tuple(fields) => Ok(Kind::Tuple(
            fields.iter().map(platform_kind).collect::<Result<_>>()?,
        )),
        KindExpr::Set { element, .. } => Ok(Kind::Set(Box::new(platform_kind(element)?))),
        KindExpr::Map { key, value, .. } => Ok(Kind::Map(
            Box::new(platform_kind(key)?),
            Box::new(platform_kind(value)?),
        )),
        KindExpr::Option(inner) => Ok(Kind::Option(Box::new(platform_kind(inner)?))),
        _ => Err(format!("unavailable catalog representation for {expr:?}")),
    }
}

impl Module {
    pub(super) fn select_call(
        &self,
        binding: CatalogBinding,
        args: &[Value],
        projection: Option<Selection>,
        syntax: Option<&mech_syntax::document::SyntaxNode>,
    ) -> Result<(Signature, Arc<CheckedCatalog>)> {
        let name = binding.name();
        let host = self.catalog.distribution.as_deref();
        let declaration = match host {
            Some(catalog) => catalog.source_type_declaration(name).cloned(),
            None => mech_core::maintained_source_type_declaration(name).ok(),
        }
        .ok_or_else(|| format!("missing type declaration for {name}"))?;
        // A selection count cannot exceed the input extent, regardless of
        // lane representation. Validate this witness before numeric promotion
        // can mask the invalid size. The scheme still selects every port.
        let combination_axes = if name == "combinatorics/n-choose-k"
            && let [source, count] = args
            && let Kind::Matrix(_, axes) = &source.kind
        {
            let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice() else {
                return Err("combinations need a statically witnessed input extent".into());
            };
            let n = h
                .checked_mul(*w)
                .and_then(|n| usize::try_from(n).ok())
                .ok_or("input extent overflow")?;
            let k = count
                .number()
                .and_then(Number::as_u64)
                .and_then(|k| usize::try_from(k).ok())
                .filter(|k| *k > 0 && *k <= n)
                .ok_or("expected a fixed positive selection no larger than the input")?;
            let width = crate::combinations::checked_combination_count(n, k)
                .filter(|w| w.checked_mul(k).is_some())
                .ok_or("combination extent overflow")?;
            Some(vec![Size::Fixed(k as u64), Size::Fixed(width as u64)])
        } else {
            None
        };
        let (mut overload, rule) = if let Some(resolved) = projection {
            resolved
        } else {
            let mut inputs = args
                .iter()
                .enumerate()
                .map(|(i, arg)| {
                    argument(arg).map_err(|e| format!("argument {} of {name}: {e}", i + 1))
                })
                .collect::<Result<Vec<_>>>()?;
            // Project both original values first, so a unit or a nominal
            // key cannot be erased by substituting its peer. Only the
            // overload sees the widened type. The call still records the
            // original input kinds and emits their checked stores.
            if let ([left, right], Some(syntax)) = (args, syntax)
                && let Some((fixed, open)) = crate::source_semantics::checked_row_set_peer(
                    name,
                    &left.kind,
                    &right.kind,
                    syntax,
                )
            {
                inputs[fixed] = inputs[open].clone();
            }
            crate::function::resolve_value_call(name, &declaration, &inputs, None)
                .map_err(|e| format!("{}: {}", e.code(), e.message(name)))?
        };
        let [result] = overload.outputs.as_ref() else {
            return Err(format!("expected one result from {name}"));
        };
        let matrix = matches!(result.kind(), KindExpr::Matrix { .. });
        let contract = match host {
            Some(catalog) => catalog
                .source_operation_contract(name, args.len(), matrix)
                .cloned(),
            None => mech_core::maintained_operation_contract(name, args.len(), matrix),
        }
        .ok_or_else(|| format!("missing operation contract for {name}"))?;
        if contract.interaction != ExternalInteraction::Pure {
            return Err(format!(
                "catalog call {name} needs explicit provider authority"
            ));
        }
        let mut result = platform_kind(result.kind())?;
        if let (Some(axes), Kind::Matrix(_, result_axes)) = (combination_axes, &mut result) {
            *result_axes = axes;
            overload.outputs[0] = argument(&Value::unknown(&result))?;
        }
        let signature = Signature {
            inputs: overload
                .conversions
                .iter()
                .map(|c| {
                    Ok(Param {
                        name: None,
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
                binding,
                rule,
                declaration,
                contract,
                overload,
            }),
        ))
    }
}
