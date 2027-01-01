//! Canonical qualifiers -> generated structured loops and staged yields.
//! No collection, body operation, or source expression executes while lowering.
use super::native_match_lowering::Builder;
use crate::native_artifact::{
    NativeArtifactLoweringError as Error, NativeCollectionLoop, NativeControlLoop,
    NativeIterationAction as Action, NativeIterationTerminator as Terminator,
    NativeMatchAction as Scalar, NativeMatchOrigin as Origin, NativeMatchTerminator as Term,
    NativeMatchValue as Value, NativeProgramCollection, NativeProgramType,
};
use crate::{
    CollectionPattern, ComprehensionDeclaration, ComprehensionKind, ComprehensionStep,
    ComprehensionValue, ControlOperationBody, MatchPatternValue,
};
use mech_core::{CardinalitySpec, DimensionExpr, FloatWidth, IntegerWidth, Schema, SchemaBody};
use std::collections::BTreeMap;

fn unsupported(at: Origin, feature: &'static str) -> Error {
    Error::UnsupportedNode {
        node: at.node(),
        feature,
    }
}
fn invalid(at: Origin) -> Error {
    Error::InvalidBinding {
        node: Some(at.node()),
    }
}
fn at(owner: Origin, block: u32, local: Option<u32>) -> Origin {
    Origin {
        node: owner.node(),
        block: Some(block),
        local,
    }
}
pub(crate) fn element_supported(body: &SchemaBody) -> bool {
    scalar_element_supported(body)
        || matches!(body, SchemaBody::UnsignedInteger(IntegerWidth::W128))
        || matches!(body, SchemaBody::Tuple(items)
            if !items.is_empty() && items.iter().all(element_supported))
        || matches!(body, SchemaBody::Enum { variants, .. }
            if variants.iter().all(|variant|
                variant.payload.as_ref().is_none_or(element_supported)))
}

fn scalar_element_supported(body: &SchemaBody) -> bool {
    matches!(
        body,
        SchemaBody::Bool
            | SchemaBody::Index
            | SchemaBody::String
            | SchemaBody::UnsignedInteger(
                IntegerWidth::W8 | IntegerWidth::W16 | IntegerWidth::W32 | IntegerWidth::W64
            )
            | SchemaBody::SignedInteger(IntegerWidth::W64)
            | SchemaBody::FloatingPoint(FloatWidth::W64)
    )
}

/// Matrix blocks retain their checked geometry. The compact bank appends in
/// column-major order; the managed boundary permutes to canonical row-major
/// order once, after all blocks have agreed on their row count.
pub(crate) fn row_block_supported(schema: &mech_core::Schema) -> bool {
    matches!(schema.body(), SchemaBody::Matrix { element, dimensions }
        if dimensions.len() == 2
            && (scalar_element_supported(element)
                || element.as_ref() == &SchemaBody::FloatingPoint(FloatWidth::W32)))
        && schema
            .dimension_parameters()
            .iter()
            .all(|parameter| parameter.lifetime() == mech_core::DimensionLifetime::Turn)
}

pub(crate) fn is_u64_pair(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Tuple(fields)
        if fields.as_ref() == [SchemaBody::UnsignedInteger(IntegerWidth::W64), SchemaBody::UnsignedInteger(IntegerWidth::W64)])
}

pub(crate) use crate::artifact::{accepts_u64_row_key, is_u64_row_key};

pub(super) fn coordinate_set_map(key: &SchemaBody, value: &SchemaBody) -> bool {
    is_u64_pair(key)
        && matches!(value, SchemaBody::Set { element, cardinality: CardinalitySpec::Dynamic { upper_bound: None } }
            if element.as_ref() == &SchemaBody::UnsignedInteger(IntegerWidth::W64)
                || is_u64_pair(element))
}

#[cfg(any(feature = "pure_text", feature = "map_ops", feature = "sequence_buffers"))]
pub(super) fn coordinate_word_map(key: &SchemaBody, value: &SchemaBody) -> bool {
    is_u64_pair(key) && value == &SchemaBody::UnsignedInteger(IntegerWidth::W64)
}

#[cfg(any(feature = "pure_text", feature = "map_ops", feature = "sequence_buffers"))]
pub(super) fn coordinate_map(key: &SchemaBody, value: &SchemaBody) -> bool {
    coordinate_word_map(key, value) || coordinate_set_map(key, value)
}

fn coordinate_set_entry(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Tuple(fields)
        if matches!(fields.as_ref(), [key, value] if coordinate_set_map(key, value)))
}

pub(crate) fn collection_element(kind: ComprehensionKind, schema: &Schema) -> Option<&SchemaBody> {
    match (kind, schema.body()) {
        (ComprehensionKind::Set, SchemaBody::Set { element, cardinality })
            if (element.as_ref() == &SchemaBody::UnsignedInteger(IntegerWidth::W64)
                || is_u64_pair(element))
                && matches!(
                    (cardinality, schema.dimension_parameters()),
                    (CardinalitySpec::Dynamic { upper_bound: None }, [])
                        | (CardinalitySpec::Exact(DimensionExpr::Parameter(_)), [_])
                ) =>
        {
            Some(element)
        }
        (ComprehensionKind::Set, SchemaBody::Set { element, cardinality })
            if is_u64_row_key(element)
                && matches!(cardinality, CardinalitySpec::Dynamic { upper_bound: None }
                    | CardinalitySpec::Exact(DimensionExpr::Constant(_) | DimensionExpr::Parameter(_)))
                && schema.dimension_parameters().iter().all(|parameter|
                    parameter.lifetime() == mech_core::DimensionLifetime::Turn) =>
        {
            Some(element)
        }
        // A block copies packed FP32 cells without exposing them as scalar
        // instructions or widening the set of supported scalar generators.
        (ComprehensionKind::MatrixHorizontalBlocks { .. }, SchemaBody::Matrix { element, .. })
            if row_block_supported(schema) => Some(element),
        (
            ComprehensionKind::Matrix
            | ComprehensionKind::MatrixPreserveShape
            | ComprehensionKind::MatrixHorizontalBlocks { .. },
            SchemaBody::Matrix { element, .. },
        ) if element_supported(element) || coordinate_set_entry(element) => Some(element),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct QualifierContext<'a> {
    owner: Origin,
    declaration: &'a ComprehensionDeclaration,
    arguments: &'a [Value],
    collection: u32,
}

impl Builder<'_> {
    fn collection_read(
        &self,
        value: ComprehensionValue,
        arguments: &[Value],
        locals: &BTreeMap<u32, Value>,
        owner: Origin,
    ) -> Result<Value, Error> {
        match value {
            ComprehensionValue::Input(index) => arguments.get(index as usize).copied(),
            ComprehensionValue::Local(index) => locals.get(&index).copied(),
            ComprehensionValue::Constant(id) => self.constants.get(&id).copied(),
        }
        .ok_or_else(|| invalid(owner))
    }

    pub(super) fn fixed_element_type(&self, element: &SchemaBody, owner: Origin) -> Result<NativeProgramType, Error> {
        let ordinal = self.artifact.schemas().entries().position(|entry| {
            let schema = entry.schema();
            schema.body() == element && schema.dimension_parameters().is_empty()
        })
            .and_then(|ordinal| u32::try_from(ordinal).ok())
            .ok_or_else(|| invalid(owner))?;
        self.type_for_schema(mech_core::SchemaId::new(ordinal))
    }

    pub(super) fn comprehension(
        &mut self,
        owner: Origin,
        declaration: &ComprehensionDeclaration,
        arguments: &[Value],
        output: Value,
    ) -> Result<(u32, u32), Error> {
        if !self.allow_collections
            || collection_element(declaration.kind, self.ty(output).definition()).is_none()
        {
            return Err(unsupported(owner, "native collection construction kind"));
        }
        let collection = u32::try_from(self.collections.len()).map_err(|_| invalid(owner))?;
        self.collections.push(None);
        let parent = self.current_iteration;
        let parent_collection = self.current_collection.replace(collection);
        let begin = self.block(owner, Scalar::None)?;
        self.blocks[begin as usize].action = Action::CollectionBegin { collection };
        let finish = self.block(owner, Scalar::None)?;
        self.blocks[finish as usize].action = Action::CollectionFinish { collection };
        let mut generators = Vec::new();
        let body = self.collection_steps(
            &QualifierContext {
                owner,
                declaration,
                arguments,
                collection,
            },
            0,
            BTreeMap::new(),
            &mut generators,
            finish,
        );
        self.current_collection = parent_collection;
        let (entry, tail, push) = body?;
        self.link(begin, entry);
        self.link(tail, finish);
        if declaration.kind == ComprehensionKind::MatrixPreserveShape && generators.len() != 1 {
            return Err(invalid(owner));
        }
        let block_row_source = match declaration.kind {
            ComprehensionKind::MatrixHorizontalBlocks {
                rows: crate::MatrixBlockRows::InputMatrixElements { input },
            } => Some(*arguments.get(input as usize).ok_or_else(|| invalid(owner))?),
            _ => None,
        };
        self.collections[collection as usize] = Some(NativeProgramCollection {
            origin: owner,
            parent,
            parent_collection,
            kind: declaration.kind,
            block_row_source,
            output,
            result: crate::native_artifact::NativeCollectionResult::Materialized,
            string_span_projection: None,
            string_element_map_projection: None,
            generators: generators.into(),
            begin,
            push,
            finish,
        });
        Ok((begin, finish))
    }

    fn collection_steps(
        &mut self,
        context: &QualifierContext<'_>,
        start: usize,
        mut locals: BTreeMap<u32, Value>,
        generators: &mut Vec<u32>,
        skip: u32,
    ) -> Result<(u32, u32, u32), Error> {
        let QualifierContext {
            owner,
            declaration,
            arguments,
            collection,
        } = *context;
        let site = at(owner, declaration.id.0, None);
        let entry = self.block(site, Scalar::None)?;
        let mut tail = entry;
        for (offset, step) in declaration.steps.iter().enumerate().skip(start) {
            match step {
                ComprehensionStep::Generator { source, pattern } => {
                    if self.loop_depth > crate::MAX_CONTROL_DEPTH {
                        return Err(unsupported(
                            owner,
                            "native loop nesting exceeds control depth",
                        ));
                    }
                    let source = self.collection_read(*source, arguments, &locals, owner)?;
                    let id = u32::try_from(self.iterations.len()).map_err(|_| invalid(owner))?;
                    self.iterations.push(None);
                    generators.push(id);
                    let parent = self.current_iteration;
                    let initialize = self.block(site, Scalar::None)?;
                    self.blocks[initialize as usize].action = Action::Initialize { iteration: id };
                    self.link(tail, initialize);
                    self.current_iteration = Some(id);
                    self.loop_depth += 1;
                    let nested = (|| {
                        let mut structural = false;
                        let source_element = match self.ty(source).definition().body() {
                            SchemaBody::Matrix { element, .. } | SchemaBody::Set { element, .. } =>
                                Some(element.as_ref()),
                            _ => None,
                        };
                        let element = match pattern {
                            CollectionPattern::Wildcard => None,
                            CollectionPattern::Bind { local, schema } => {
                                let ty = self.type_for_schema(*schema)?;
                                let body = ty.definition().body();
                                let optional_word = matches!(body, SchemaBody::Option(inner)
                                    if inner.as_ref() == &SchemaBody::UnsignedInteger(IntegerWidth::W64));
                                let row_key = matches!(self.ty(source).definition().body(), SchemaBody::Set { element, .. }
                                    if accepts_u64_row_key(element, body));
                                if !row_key && (!(element_supported(body) || optional_word)
                                    || !ty.definition().dimension_parameters().is_empty())
                                {
                                    return Err(unsupported(
                                        owner,
                                        "native generator binding kind",
                                    ));
                                }
                                let value = if let Some(element @ SchemaBody::Option(inner)) = source_element
                                    && inner.as_ref() == body
                                {
                                    structural = true;
                                    self.value(self.fixed_element_type(element, owner)?)?
                                } else {
                                    let value = self.value(ty)?;
                                    if locals.insert(*local, value).is_some() {
                                        return Err(invalid(owner));
                                    }
                                    value
                                };
                                Some(value)
                            }
                            CollectionPattern::Tuple(_) => {
                                let Some(element @ SchemaBody::Tuple(_)) = source_element
                                    .filter(|element| element_supported(element))
                                else {
                                    return Err(unsupported(owner, "native tuple generator element kind"));
                                };
                                structural = true;
                                Some(self.value(self.fixed_element_type(element, owner)?)?)
                            }
                            _ => {
                                return Err(unsupported(
                                    owner,
                                    "native structural generator pattern",
                                ));
                            }
                        };
                        let header = self.block(site, Scalar::None)?;
                        let body = self.block(site, Scalar::None)?;
                        self.blocks[body as usize].action =
                            Action::CollectionElement { iteration: id };
                        let latch = self.block(site, Scalar::None)?;
                        self.blocks[latch as usize].action = Action::Latch { iteration: id };
                        let matched = if structural {
                            let pattern = pattern.map(&|schema| *schema, &|value| match *value {
                                ComprehensionValue::Constant(id) => MatchPatternValue::Literal(id),
                                ComprehensionValue::Local(index) => MatchPatternValue::Binding(index),
                                ComprehensionValue::Input(index) => MatchPatternValue::Input(index),
                            });
                            self.structural_pattern(
                                site, &pattern, element.ok_or_else(|| invalid(owner))?, body, latch,
                                &mut locals,
                            )?
                        } else {
                            body
                        };
                        let (rest, end, push) =
                            self.collection_steps(context, offset + 1, locals, generators, latch)?;
                        self.link(matched, rest);
                        self.link(end, latch);
                        self.link(latch, header);
                        Ok((element, header, body, latch, push))
                    })();
                    self.loop_depth -= 1;
                    self.current_iteration = parent;
                    let (element, header, body, latch, push) = nested?;
                    let exit = self.block(site, Scalar::None)?;
                    self.blocks[header as usize].terminator = Terminator::Header {
                        iteration: id,
                        body,
                        exit,
                    };
                    self.link(initialize, header);
                    self.iterations[id as usize] =
                        Some(NativeControlLoop::Collection(NativeCollectionLoop {
                            origin: site,
                            parent,
                            collection,
                            source: crate::native_artifact::NativeCollectionSource::Value(source),
                            element,
                            initialize,
                            header,
                            body,
                            latch,
                            exit,
                        }));
                    return Ok((entry, exit, push));
                }
                ComprehensionStep::Filter(value) => {
                    let condition = self.collection_read(*value, arguments, &locals, owner)?;
                    if self.ty(condition).scalar_kind()
                        != Some(crate::native_artifact::NativeScalarKind::Bool)
                    {
                        return Err(invalid(owner));
                    }
                    let next = self.block(site, Scalar::None)?;
                    self.blocks[tail as usize].terminator = Term::Branch {
                        condition,
                        yes: next,
                        no: skip,
                    }
                    .into();
                    tail = next;
                }
                ComprehensionStep::Operation(operation) => {
                    let args = operation
                        .inputs
                        .iter()
                        .map(|value| self.collection_read(*value, arguments, &locals, owner))
                        .collect::<Result<Vec<_>, _>>()?;
                    let result = self.value(self.type_for_schema(operation.schema)?)?;
                    let operation_site = at(owner, declaration.id.0, Some(operation.local));
                    let (first, last) = match &operation.body {
                        ControlOperationBody::RequireCurrent(_) => {
                            return Err(unsupported(
                                operation_site,
                                "current observation requires a resident turn",
                            ));
                        }
                        ControlOperationBody::Assert => {
                            self.assertion(operation_site, &args, result)?
                        }
                        ControlOperationBody::Operation {
                            operation,
                            contract,
                        } => {
                            let block = self.primitive(
                                operation_site,
                                operation,
                                *contract,
                                &args,
                                result,
                            )?;
                            (block, block)
                        }
                        ControlOperationBody::Match(control) => {
                            self.matched(operation_site, control, &args, result)?
                        }
                        ControlOperationBody::Iteration(control) => {
                            self.iteration(operation_site, control, &args, result)?
                        }
                        ControlOperationBody::Comprehension(control) => {
                            self.comprehension(operation_site, control, &args, result)?
                        }
                        _ => return Err(unsupported(owner, "native collection body lifecycle")),
                    };
                    self.link(tail, first);
                    tail = last;
                    if locals.insert(operation.local, result).is_some() {
                        return Err(invalid(owner));
                    }
                }
            }
        }
        let value = self.collection_read(declaration.yield_value, arguments, &locals, owner)?;
        let yielded = self.ty(value).definition();
        let supported = if matches!(
            declaration.kind,
            ComprehensionKind::MatrixHorizontalBlocks { .. }
        ) {
            row_block_supported(yielded)
        } else if declaration.kind == ComprehensionKind::Set && is_u64_row_key(yielded.body()) {
            true
        } else {
            (element_supported(yielded.body())
                || (declaration.kind == ComprehensionKind::Matrix && coordinate_set_entry(yielded.body())))
                && yielded.dimension_parameters().is_empty()
        };
        if !supported {
            return Err(unsupported(owner, "native collected yield kind"));
        }
        let push = self.block(site, Scalar::None)?;
        self.blocks[push as usize].action = Action::CollectionPush { collection, value };
        self.link(tail, push);
        Ok((entry, push, push))
    }
}
