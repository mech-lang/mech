//! Detached physical values for runtime clients. Quantities retain the stored
//! magnitude (in the declared unit), never its reference-unit conversion.
//! The Draft 16 state alongside this snapshot owns the semantic kind.

use crate::RuntimeValueSnapshot;
use mech_core::{
    CardinalitySpec, DimensionExpr, GenericError, IntegerInterval, MResult, MechError, SchemaBody,
    SchemaDraft, SchemaField, SchemaTableBuilder,
    snapshot::{
        Complex32Bits, Complex64Bits, F32Bits, F64Bits, MapEntryDraft, NamedValueDraft,
        SnapshotValidationContext, TableColumnDraft, ValueDataDraft as Data, ValueDraft,
    },
};
use mech_engine::draft16::{Kind, Number, NumericKind, Repr, Size, Value};

fn invalid(why: impl std::fmt::Debug) -> MechError {
    MechError::new(
        GenericError {
            msg: format!("invalid Draft 16 runtime snapshot: {why:?}"),
        },
        None,
    )
    .with_compiler_loc()
}

pub(super) fn snapshot(v: &Value) -> MResult<Option<RuntimeValueSnapshot>> {
    // Check the whole kind before accessing any payload. An opaque field must
    // remain private even if its representation happens to be copyable.
    let Some(body) = schema(v.kind()) else {
        return Ok(None);
    };
    let draft = SchemaDraft {
        dimension_parameters: Box::new([]),
        body,
    };
    let schema = match draft.finalize() {
        // In particular, a complex float can be a key in Draft 16 while
        // canonical snapshot v1 cannot represent the collection. Keep the
        // original value in the session without inventing a legacy key.
        Err(mech_core::SemanticModelError::SchemaNotKeyableV1) => {
            return Ok(None);
        }
        result => result.map_err(invalid)?,
    };
    let mut builder = SchemaTableBuilder::new();
    let handle = builder.insert(schema).map_err(invalid)?;
    let built = builder.finish().map_err(invalid)?;
    let draft = ValueDraft {
        schema: built.resolve(handle).map_err(invalid)?,
        shape_values: Box::new([]),
        data: payload(v).ok_or_else(|| invalid("missing or incompatible value"))?,
    };
    let value = draft
        .finalize(&SnapshotValidationContext::new(&built.table))
        .map_err(invalid)?;
    RuntimeValueSnapshot::from_value(value).map(Some)
}

fn numeric_schema(kind: &NumericKind) -> Option<SchemaBody> {
    use SchemaBody as S;
    // The current snapshot wire vocabulary has no complex rational scalar.
    // Preserve both reduced components without rounding either to binary64.
    if kind.repr == Repr::Cr64 {
        return Some(S::Tuple(Box::new([S::Rational64, S::Rational64])));
    }
    let base = kind.repr.builtin()?.schema_body();
    let Some(range) = &kind.interval else {
        return Some(base);
    };
    if range.is_empty() {
        // Legacy intervals have no empty form. An empty matrix can still
        // have a perfectly well-defined underlying numeric representation.
        return Some(base);
    }
    Some(S::IntegerInterval(match base {
        S::UnsignedInteger(width) => IntegerInterval::Unsigned {
            width,
            lower: (&range.lo).try_into().ok()?,
            upper: (&range.hi).try_into().ok()?,
            upper_inclusive: true,
        },
        S::SignedInteger(width) => IntegerInterval::Signed {
            width,
            lower: (&range.lo).try_into().ok()?,
            upper: (&range.hi).try_into().ok()?,
            upper_inclusive: true,
        },
        _ => return None,
    }))
}

fn fields(kinds: &[(String, Kind)]) -> Option<Box<[SchemaField]>> {
    kinds
        .iter()
        .map(|(name, k)| {
            Some(SchemaField {
                name: name.clone(),
                schema: schema(k)?,
            })
        })
        .collect()
}

fn schema(kind: &Kind) -> Option<SchemaBody> {
    use SchemaBody as S;
    let dynamic = CardinalitySpec::Dynamic { upper_bound: None };
    Some(match kind {
        Kind::Numeric(k) => numeric_schema(k)?,
        Kind::String => S::String,
        Kind::Bool => S::Bool,
        Kind::Tuple(kinds) => S::Tuple(kinds.iter().map(schema).collect::<Option<_>>()?),
        Kind::Record(kinds) => S::Record(fields(kinds)?),
        Kind::Matrix(element, axes) => S::Matrix {
            element: Box::new(schema(element)?),
            dimensions: axes
                .iter()
                .map(|axis| match axis {
                    Size::Fixed(n) => Some(DimensionExpr::Constant(*n)),
                    _ => None,
                })
                .collect::<Option<_>>()?,
        },
        Kind::Table(kinds, Size::Fixed(n)) => S::Table {
            columns: fields(kinds)?,
            rows: DimensionExpr::Constant(*n).into(),
        },
        Kind::Set(k) => S::Set {
            element: Box::new(schema(k)?),
            cardinality: dynamic,
        },
        Kind::Map(k, v) => S::Map {
            key: Box::new(schema(k)?),
            value: Box::new(schema(v)?),
            cardinality: dynamic,
        },
        // No materialized public snapshot for nominal values, contexts,
        // functions, kind values or unresolved kinds.
        _ => return None,
    })
}

fn number(n: &Number) -> Option<Data> {
    let as32 = |n: &Number| {
        let x = n.as_f64()? as f32;
        x.is_finite().then(|| F32Bits::from_f32(x))
    };
    let as64 = |n: &Number| n.as_f64().filter(|x| x.is_finite()).map(F64Bits::from_f64);
    Some(match n.kind()?.repr {
        Repr::U8 => Data::U8(n.as_integer()?.try_into().ok()?),
        Repr::U16 => Data::U16(n.as_integer()?.try_into().ok()?),
        Repr::U32 => Data::U32(n.as_integer()?.try_into().ok()?),
        Repr::U64 => Data::U64(n.as_integer()?.try_into().ok()?),
        Repr::U128 => Data::U128(n.as_integer()?.try_into().ok()?),
        Repr::I8 => Data::I8(n.as_integer()?.try_into().ok()?),
        Repr::I16 => Data::I16(n.as_integer()?.try_into().ok()?),
        Repr::I32 => Data::I32(n.as_integer()?.try_into().ok()?),
        Repr::I64 => Data::I64(n.as_integer()?.try_into().ok()?),
        Repr::I128 => Data::I128(n.as_integer()?.try_into().ok()?),
        Repr::F32 => Data::F32(as32(n)?),
        Repr::F64 => Data::F64(as64(n)?),
        Repr::C32 => Data::Complex32(Complex32Bits::new(
            as32(&n.real().ok()?)?,
            as32(&n.imag().ok()?)?,
        )),
        Repr::C64 => Data::Complex64(Complex64Bits::new(
            as64(&n.real().ok()?)?,
            as64(&n.imag().ok()?)?,
        )),
        Repr::R64 => {
            let stored = n.as_rational()?;
            Data::Rational64 {
                numerator: stored.numer().try_into().ok()?,
                denominator: stored.denom().try_into().ok()?,
            }
        }
        Repr::Cr64 => Data::Tuple(Box::new([
            number(&n.real().ok()?)?,
            number(&n.imag().ok()?)?,
        ])),
    })
}

fn payload(v: &Value) -> Option<Data> {
    let elements = || v.items()?.iter().map(payload).collect::<Option<_>>();
    Some(match v.kind() {
        Kind::Numeric(_) => number(v.number()?)?,
        Kind::String => Data::String(v.text()?.to_owned()),
        Kind::Bool => Data::Bool(v.boolean()?),
        Kind::Tuple(_) => Data::Tuple(elements()?),
        // Mech linear selectors visit columns first. Snapshot cells visit
        // rows first, so transpose the traversal while projecting each cell.
        Kind::Matrix(_, axes) => match axes.as_slice() {
            [Size::Fixed(rows), Size::Fixed(cols)] if *rows > 1 && *cols > 1 => {
                let rows = usize::try_from(*rows).ok()?;
                let cols = usize::try_from(*cols).ok()?;
                let cells = v.items()?;
                if rows.checked_mul(cols)? != cells.len() {
                    return None;
                }
                Data::Matrix(
                    (0..cells.len())
                        .map(|i| payload(&cells[(i % cols) * rows + i / cols]))
                        .collect::<Option<_>>()?,
                )
            }
            _ => Data::Matrix(elements()?),
        },
        Kind::Set(_) => Data::Set(elements()?),
        Kind::Record(fields) if fields.len() == v.items()?.len() => Data::Record(
            fields
                .iter()
                .zip(v.items()?)
                .map(|((name, _), cell)| {
                    Some(NamedValueDraft {
                        name: name.clone(),
                        value: payload(cell)?,
                    })
                })
                .collect::<Option<_>>()?,
        ),
        Kind::Table(fields, _) => {
            let rows = v.items()?;
            Data::Table(
                fields
                    .iter()
                    .enumerate()
                    .map(|(i, (name, _))| {
                        Some(TableColumnDraft {
                            name: name.clone(),
                            values: rows
                                .iter()
                                .map(|row| payload(row.items()?.get(i)?))
                                .collect::<Option<_>>()?,
                        })
                    })
                    .collect::<Option<_>>()?,
            )
        }
        Kind::Map(..) => {
            let items = v.items()?;
            if items.len() % 2 != 0 {
                return None;
            }
            let (keys, values) = items.split_at(items.len() / 2);
            Data::Map(
                keys.iter()
                    .zip(values)
                    .map(|(key, value)| {
                        Some(MapEntryDraft {
                            items: Box::new([payload(key)?, payload(value)?]),
                        })
                    })
                    .collect::<Option<_>>()?,
            )
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_engine::draft16::{Host, Module, Program, State};

    fn run(source: &str, optimized: bool) -> State {
        let mut program = Program::default();
        program.set_optimized(optimized);
        program
            .link(Module::compile("main", source, &[]).unwrap())
            .unwrap();
        let mut state = State::default();
        program
            .run("main", &mut Host::default(), &mut state)
            .unwrap();
        state
    }

    #[test]
    fn canonical_drafts_preserve_width_units_and_rounding() {
        for optimized in [false, true] {
            let state = run(
                r#"
wide<u128> := 340282366920938463463374607431768211455
x<ft_r64> := 0.1
z<cr64> := 3 + 4i
c<c32> := 3 + 4i
row<[m_f32]:1,3> := [1, -0.0, 3]
~grid<[u8]:2,3> := [1 2 3; 4 5 6]
selected := grid[2]
grid[2] = 9
measurements := | d<m> t<s> | 100 10 | 100<ft> 2 |
record := {count: wide, active: true}
counts := {"a": 2u64, "b": 1u64}
unique := {1u8, 2u8}
"#,
                optimized,
            );
            let get = |name: &str| {
                snapshot(state.get(name).unwrap())
                    .unwrap()
                    .expect("public value")
                    .value()
                    .canonical_data_draft()
                    .unwrap()
            };
            assert_eq!(get("wide"), Data::U128(u128::MAX));
            let ratio = |numerator, denominator| Data::Rational64 {
                numerator,
                denominator,
            };
            assert_eq!(get("x"), ratio(1, 10));
            assert_eq!(get("z"), Data::Tuple(Box::new([ratio(3, 1), ratio(4, 1)])));
            let f = F32Bits::from_f32;
            assert_eq!(get("c"), Data::Complex32(Complex32Bits::new(f(3.), f(4.))));
            assert_eq!(
                get("row"),
                Data::Matrix(Box::new([
                    Data::F32(f(1.)),
                    Data::F32(f(-0.)),
                    Data::F32(f(3.))
                ]))
            );
            assert_eq!(get("selected"), Data::U8(4));
            assert_eq!(
                get("grid"),
                Data::Matrix(Box::new([1, 2, 3, 9, 5, 6].map(Data::U8)))
            );
            let Data::Table(columns) = get("measurements") else {
                panic!("expected table")
            };
            assert_eq!(columns[0].values[1], Data::F64(F64Bits::from_f64(30.48)));
            assert_eq!(columns[1].values[0], Data::F64(F64Bits::from_f64(10.0)));
            assert!(matches!(get("record"), Data::Record(fields) if fields.len() == 2));
            assert!(matches!(get("unique"), Data::Set(xs) if xs.len() == 2));
            assert!(
                matches!(get("counts"), Data::Map(pairs) if pairs.len() == 2 &&
                pairs.iter().any(|p| p.items.as_ref() == [Data::String("a".into()), Data::U64(2)]))
            );
        }
    }

    #[test]
    fn projection_rejects_unresolved_values_and_hides_nested_nominals() {
        let unknown = Value::numeric(Number::unknown(NumericKind::scalar(Repr::F64)));
        assert!(snapshot(&unknown).is_err());
        let state = run(
            "<month> ::= <u8:1..=12>\na<month> := 6\nb := (a, 42u8)",
            false,
        );
        for name in ["a", "b"] {
            assert!(snapshot(state.get(name).unwrap()).unwrap().is_none());
        }
    }
}
